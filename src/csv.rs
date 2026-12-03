//! Owned, bounded CSV byte scanner shared by both runtime CSV operations.
use std::collections::VecDeque;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

pub(crate) const CSV_MAX_RECORD_BYTES: usize = 16_777_216;
const BUFFER_SIZE: usize = 8192;

#[derive(Clone, Debug)]
pub(crate) struct CsvControl {
    pub(crate) deadline: Option<Instant>,
    pub(crate) cancel: Option<Arc<AtomicBool>>,
}

impl CsvControl {
    fn poll(&self) -> Result<(), CsvReadError> {
        if self.cancel.as_ref().is_some_and(|c| c.load(Ordering::Acquire)) {
            return Err(CsvReadError::Cancelled);
        }
        if self.deadline.is_some_and(|d| Instant::now() >= d) {
            return Err(CsvReadError::Deadline);
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct CsvPos {
    pub(crate) offset: u64,
    pub(crate) line: u64,
    pub(crate) column: u64,
    pub(crate) record: u64,
    pub(crate) field: usize,
}
impl CsvPos {
    fn initial() -> Self {
        Self { offset: 0, line: 1, column: 1, record: 1, field: 1 }
    }
}

#[derive(Debug)]
pub(crate) struct CsvField {
    pub(crate) text: String,
    pub(crate) start: CsvPos,
}
#[derive(Debug)]
pub(crate) struct CsvRecord {
    pub(crate) start: CsvPos,
    pub(crate) fields: Vec<CsvField>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CsvIssue {
    QuoteInBare, AfterQuote, UnclosedQuote, BareCr, InvalidUtf8, RecordLimit, CounterOverflow,
}
#[derive(Debug)]
pub(crate) enum CsvReadError {
    Cancelled,
    Deadline,
    Data { at: CsvPos, kind: CsvIssue },
    NotRegular,
    Io { operation: String, message: String },
}

#[derive(Clone, Copy)]
enum State { Start, Bare, Quoted, AfterQuote }

struct Boundary {
    start: CsvPos,
    begin: usize,
    end: usize,
    quoted: bool,
}

pub(crate) struct CsvReader<R: Read> {
    reader: BufReader<R>,
    pending: VecDeque<u8>,
    pos: CsvPos,
    initial: bool,
}

impl<R: Read> CsvReader<R> {
    pub(crate) fn new(reader: R) -> Self {
        Self { reader: BufReader::with_capacity(BUFFER_SIZE, reader),
            pending: VecDeque::with_capacity(3), pos: CsvPos::initial(), initial: true }
    }

    pub(crate) fn position(&self) -> CsvPos { self.pos }
    pub(crate) fn finish(self) {}

    fn peek(&mut self, control: &CsvControl) -> Result<Option<u8>, CsvReadError> {
        if let Some(&byte) = self.pending.front() { return Ok(Some(byte)); }
        if self.reader.buffer().is_empty() { control.poll()?; }
        let buf = self.reader.fill_buf().map_err(|e| CsvReadError::Io {
            operation: "read".into(), message: e.to_string(),
        })?;
        if let Some(&byte) = buf.first() {
            self.reader.consume(1);
            self.pending.push_back(byte);
            Ok(Some(byte))
        } else { Ok(None) }
    }

    fn bom(&mut self, control: &CsvControl) -> Result<(), CsvReadError> {
        if !self.initial { return Ok(()); }
        self.initial = false;
        // Probe up to three bytes without consuming a partial BOM as a prefix.
        while self.pending.len() < 3 {
            control.poll()?;
            let buf = self.reader.fill_buf().map_err(|e| CsvReadError::Io {
                operation: "read".into(), message: e.to_string(),
            })?;
            let Some(&byte) = buf.first() else { break };
            self.reader.consume(1);
            self.pending.push_back(byte);
            if self.pending.len() == 1 && byte != 0xef { break; }
            if self.pending.len() == 2 && byte != 0xbb { break; }
        }
        if self.pending.len() == 3 && self.pending[0] == 0xef
            && self.pending[1] == 0xbb && self.pending[2] == 0xbf
        {
            for _ in 0..3 {
                self.pending.pop_front();
                self.advance(false)?;
            }
        }
        Ok(())
    }

    fn fail(&self, kind: CsvIssue) -> CsvReadError {
        CsvReadError::Data { at: self.pos, kind }
    }
    fn advance(&mut self, lf: bool) -> Result<(), CsvReadError> {
        let before = self.pos;
        let Some(offset) = before.offset.checked_add(1) else { return Err(self.fail(CsvIssue::CounterOverflow)); };
        let (line, column) = if lf {
            let Some(line) = before.line.checked_add(1) else { return Err(self.fail(CsvIssue::CounterOverflow)); };
            (line, 1)
        } else {
            let Some(column) = before.column.checked_add(1) else { return Err(self.fail(CsvIssue::CounterOverflow)); };
            (before.line, column)
        };
        self.pos.offset = offset;
        self.pos.line = line;
        self.pos.column = column;
        Ok(())
    }

    fn next_field(&mut self) -> Result<(), CsvReadError> {
        let Some(field) = self.pos.field.checked_add(1) else { return Err(self.fail(CsvIssue::CounterOverflow)); };
        self.pos.field = field;
        Ok(())
    }

    fn check_next_record(&self) -> Result<(), CsvReadError> {
        self.pos.record.checked_add(1).map(|_| ()).ok_or_else(|| self.fail(CsvIssue::CounterOverflow))
    }

    fn next_byte(&mut self, lf: bool, raw: &mut Vec<u8>, scanned: &mut usize,
        control: &CsvControl) -> Result<u8, CsvReadError>
    {
        if raw.len() == CSV_MAX_RECORD_BYTES { return Err(self.fail(CsvIssue::RecordLimit)); }
        let byte = self.peek(control)?.expect("byte was previously peeked");
        self.advance(lf)?;
        self.pending.pop_front();
        raw.push(byte);
        *scanned += 1;
        if *scanned == BUFFER_SIZE {
            control.poll()?;
            *scanned = 0;
        }
        Ok(byte)
    }

    fn line_end(&mut self, raw: &mut Vec<u8>, scanned: &mut usize,
        control: &CsvControl) -> Result<(), CsvReadError>
    {
        // The terminal LF is not charged, but CR before it remains charged.
        let byte = self.peek(control)?.expect("LF exists");
        debug_assert_eq!(byte, b'\n');
        self.advance(true)?;
        self.pending.pop_front();
        let _ = (raw, scanned);
        Ok(())
    }

    fn decode(raw: &[u8], start: CsvPos, boundaries: Vec<Boundary>,
        control: &CsvControl) -> Result<CsvRecord, CsvReadError>
    {
        if let Err(e) = std::str::from_utf8(raw) {
            let invalid = e.valid_up_to();
            let mut at = start;
            let mut field = 1;
            for (i, &byte) in raw[..invalid].iter().enumerate() {
                while field < boundaries.len() && i >= boundaries[field].begin { field += 1; }
                at.offset += 1;
                if byte == b'\n' { at.line += 1; at.column = 1; }
                else { at.column += 1; }
            }
            while field < boundaries.len() && invalid >= boundaries[field].begin { field += 1; }
            at.field = field;
            return Err(CsvReadError::Data { at, kind: CsvIssue::InvalidUtf8 });
        }
        let mut bytes_processed = 0usize;
        let mut fields_processed = 0usize;
        let mut fields = Vec::with_capacity(boundaries.len());
        for b in boundaries {
            let bytes = &raw[b.begin..b.end];
            let content = if b.quoted { &bytes[1..bytes.len()-1] } else { bytes };
            let mut text = String::with_capacity(content.len());
            if b.quoted { Self::decode_charge(1, &mut bytes_processed, &mut fields_processed, control)?; }
            let mut chars = std::str::from_utf8(content).expect("validated record").chars().peekable();
            while let Some(ch) = chars.next() {
                if b.quoted && ch == '"' && chars.peek() == Some(&'"') {
                    chars.next();
                    Self::decode_charge(2, &mut bytes_processed, &mut fields_processed, control)?;
                    text.push('"');
                } else {
                    Self::decode_charge(ch.len_utf8(), &mut bytes_processed, &mut fields_processed, control)?;
                    text.push(ch);
                }
            }
            if b.quoted { Self::decode_charge(1, &mut bytes_processed, &mut fields_processed, control)?; }
            fields.push(CsvField { text, start: b.start });
            fields_processed += 1;
            if fields_processed == BUFFER_SIZE {
                control.poll()?;
                bytes_processed = 0;
                fields_processed = 0;
            }
        }
        Ok(CsvRecord { start, fields })
    }

    fn decode_charge(amount: usize, bytes: &mut usize, fields: &mut usize,
        control: &CsvControl) -> Result<(), CsvReadError>
    {
        if *bytes + amount > BUFFER_SIZE {
            control.poll()?;
            *bytes = 0;
            *fields = 0;
        }
        *bytes += amount;
        if *bytes == BUFFER_SIZE {
            control.poll()?;
            *bytes = 0;
            *fields = 0;
        }
        Ok(())
    }

    pub(crate) fn next_record(&mut self, control: &CsvControl) -> Result<Option<CsvRecord>, CsvReadError> {
        control.poll()?;
        self.bom(control)?;
        let start = self.pos;
        let mut raw = Vec::new();
        let mut scanned = 0usize;
        let mut state = State::Start;
        let mut field_start = self.pos;
        let mut begin = 0usize;
        let mut fields = Vec::new();
        let mut consumed = false;
        loop {
            let Some(byte) = self.peek(control)? else {
                if !consumed { control.poll()?; return Ok(None); }
                if matches!(state, State::Quoted) { return Err(self.fail(CsvIssue::UnclosedQuote)); }
                fields.push(Boundary { start: field_start, begin, end: raw.len(), quoted: matches!(state, State::AfterQuote) });
                self.check_next_record()?;
                let record = Self::decode(&raw, start, fields, control)?;
                control.poll()?;
                self.pos.record = self.pos.record.checked_add(1).ok_or_else(|| self.fail(CsvIssue::CounterOverflow))?;
                self.pos.field = 1;
                return Ok(Some(record));
            };
            let here = self.pos;
            if byte == b'\r' {
                // Check the raw byte limit before a lookahead can observe unrelated future errors.
                self.next_byte(false, &mut raw, &mut scanned, control)?;
                if self.peek(control)? != Some(b'\n') {
                    return Err(CsvReadError::Data { at: here, kind: CsvIssue::BareCr });
                }
                if matches!(state, State::Quoted) {
                    self.next_byte(true, &mut raw, &mut scanned, control)?;
                    consumed = true;
                    continue;
                }
                let end = raw.len() - 1; // terminal CR excluded from field text
                fields.push(Boundary { start: field_start, begin, end, quoted: matches!(state, State::AfterQuote) });
                self.check_next_record()?;
                self.line_end(&mut raw, &mut scanned, control)?;
                let record = Self::decode(&raw, start, fields, control)?;
                control.poll()?;
                self.pos.record = self.pos.record.checked_add(1).ok_or_else(|| self.fail(CsvIssue::CounterOverflow))?;
                self.pos.field = 1;
                return Ok(Some(record));
            }
            if byte == b'\n' && !matches!(state, State::Quoted) {
                fields.push(Boundary { start: field_start, begin, end: raw.len(), quoted: matches!(state, State::AfterQuote) });
                self.check_next_record()?;
                self.line_end(&mut raw, &mut scanned, control)?;
                let record = Self::decode(&raw, start, fields, control)?;
                control.poll()?;
                self.pos.record = self.pos.record.checked_add(1).ok_or_else(|| self.fail(CsvIssue::CounterOverflow))?;
                self.pos.field = 1;
                return Ok(Some(record));
            }
            if byte == b'"' && matches!(state, State::Bare) {
                return Err(self.fail(CsvIssue::QuoteInBare));
            }
            if matches!(state, State::AfterQuote) && !matches!(byte, b',' | b'"') {
                return Err(self.fail(CsvIssue::AfterQuote));
            }
            if byte == b',' && !matches!(state, State::Quoted) {
                self.pos.field.checked_add(1).ok_or_else(|| self.fail(CsvIssue::CounterOverflow))?;
                fields.push(Boundary { start: field_start, begin, end: raw.len(), quoted: matches!(state, State::AfterQuote) });
                self.next_byte(false, &mut raw, &mut scanned, control)?;
                self.next_field()?;
                field_start = self.pos;
                begin = raw.len();
                state = State::Start;
            } else {
                self.next_byte(byte == b'\n', &mut raw, &mut scanned, control)?;
                state = match (state, byte) {
                    (State::Start, b'"') => State::Quoted,
                    (State::Start, _) => State::Bare,
                    (State::Quoted, b'"') => State::AfterQuote,
                    (State::AfterQuote, b'"') => State::Quoted,
                    (other, _) => other,
                };
            }
            consumed = true;
        }
    }
}

impl CsvReader<File> {
    pub(crate) fn open(path: &str, control: &CsvControl) -> Result<Self, CsvReadError> {
        if path.contains('\0') {
            return Err(CsvReadError::Io { operation: "请求校验".into(), message: "无效 CSV 路径".into() });
        }
        control.poll()?;
        let metadata = fs::metadata(Path::new(path)).map_err(|e| CsvReadError::Io {
            operation: "metadata".into(), message: e.to_string(),
        })?;
        if !metadata.is_file() { return Err(CsvReadError::NotRegular); }
        control.poll()?;
        let file = File::open(path).map_err(|e| CsvReadError::Io {
            operation: "open".into(), message: e.to_string(),
        })?;
        control.poll()?;
        let metadata = file.metadata().map_err(|e| CsvReadError::Io {
            operation: "metadata".into(), message: e.to_string(),
        })?;
        if !metadata.is_file() { return Err(CsvReadError::NotRegular); }
        Ok(Self::new(file))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::io::{self, Cursor, Read};
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    fn control() -> CsvControl {
        CsvControl { deadline: None, cancel: None }
    }
    fn parse(bytes: &[u8]) -> Result<Vec<CsvRecord>, CsvReadError> {
        let mut reader = CsvReader::new(Cursor::new(bytes));
        let mut records = vec![];
        while let Some(record) = reader.next_record(&control())? {
            records.push(record);
        }
        reader.finish();
        Ok(records)
    }
    fn texts(record: &CsvRecord) -> Vec<&str> {
        record.fields.iter().map(|f| f.text.as_str()).collect()
    }
    fn issue(error: CsvReadError) -> (CsvPos, CsvIssue) {
        match error {
            CsvReadError::Data { at, kind } => (at, kind),
            other => panic!("expected data issue: {other:?}"),
        }
    }

    #[test]
    fn states_delimit_quoted_escaped_and_reject_bad_quotes() {
        let r = parse(b"a,b\n\"x,y\",\"a\"\"b\"\nbare,\\x\n\"line\nnext\",\"c\r\nd\"\n").unwrap();
        assert_eq!(texts(&r[0]), ["a", "b"]);
        assert_eq!(texts(&r[1]), ["x,y", "a\"b"]);
        assert_eq!(texts(&r[2]), ["bare", "\\x"]);
        assert_eq!(texts(&r[3]), ["line\nnext", "c\r\nd"]);
        for (raw, kind) in [
            (b"a\"b".as_slice(), CsvIssue::QuoteInBare),
            (b"\"a\" ".as_slice(), CsvIssue::AfterQuote),
            (b"\"a\"\t".as_slice(), CsvIssue::AfterQuote),
        ] {
            assert_eq!(issue(parse(raw).unwrap_err()).1, kind);
        }
    }

    #[test]
    fn bom_empty_last_field_and_byte_positions() {
        assert!(parse(b"").unwrap().is_empty());
        assert!(parse(b"\xef\xbb\xbf").unwrap().is_empty());
        let r = parse(b"\xef\xbb\xbfa,b\n\nx,\n").unwrap();
        assert_eq!(r.len(), 3);
        assert_eq!(r[0].start, CsvPos { offset: 3, line: 1, column: 4, record: 1, field: 1 });
        assert_eq!(r[0].fields[1].start, CsvPos { offset: 5, line: 1, column: 6, record: 1, field: 2 });
        assert_eq!(texts(&r[1]), [""]);
        assert_eq!(r[1].start, CsvPos { offset: 7, line: 2, column: 1, record: 2, field: 1 });
        assert_eq!(texts(&r[2]), ["x", ""]);
        assert_eq!(r[2].fields[1].start, CsvPos { offset: 10, line: 3, column: 3, record: 3, field: 2 });
        let r = parse(b"\xef\xbb\xbf\xef\xbb\xbf").unwrap();
        assert_eq!(texts(&r[0]), ["\u{feff}"]);
        let (at, kind) = issue(parse(b"\"unclosed").unwrap_err());
        assert_eq!(kind, CsvIssue::UnclosedQuote);
        assert_eq!(at.offset, 9);
    }

    #[test]
    fn bare_cr_rejected_and_raw_cap_counts_cr_not_terminal_lf() {
        for raw in [b"abc\r".as_slice(), b"\"a\rb\"".as_slice(), b"\"a\"\rX".as_slice()] {
            let (at, kind) = issue(parse(raw).unwrap_err());
            assert_eq!(kind, CsvIssue::BareCr);
            assert_eq!(raw[at.offset as usize], b'\r');
        }
        let ok = vec![b'x'; CSV_MAX_RECORD_BYTES];
        let mut with_lf = ok.clone();
        with_lf.push(b'\n');
        assert_eq!(parse(&with_lf).unwrap()[0].fields[0].text.len(), CSV_MAX_RECORD_BYTES);
        with_lf.push(b'z');
        assert_eq!(parse(&with_lf).unwrap().len(), 2);
        let mut too_long = ok;
        too_long.push(b'x');
        let (at, kind) = issue(parse(&too_long).unwrap_err());
        assert_eq!((kind, at.offset), (CsvIssue::RecordLimit, CSV_MAX_RECORD_BYTES as u64));
        let mut crlf = vec![b'x'; CSV_MAX_RECORD_BYTES];
        crlf.extend_from_slice(b"\r\n");
        let (at, kind) = issue(parse(&crlf).unwrap_err());
        assert_eq!((kind, at.offset), (CsvIssue::RecordLimit, CSV_MAX_RECORD_BYTES as u64));
    }

    struct Tiny<R>(R, usize);
    impl<R: Read> Read for Tiny<R> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            let n = buf.len().min(self.1);
            self.0.read(&mut buf[..n])
        }
    }
    #[test]
    fn tiny_reads_utf8_crlf_quote_and_bom_cross_boundaries() {
        let input = b"\xef\xbb\xbf\"a\"\"b\",\"\xe4\xb8\xad\r\nz\"\r\n";
        for chunk in [1, 2, 3, 8192] {
            let mut reader = CsvReader::new(Tiny(Cursor::new(input), chunk));
            let record = reader.next_record(&control()).unwrap().unwrap();
            assert_eq!(texts(&record), ["a\"b", "中\r\nz"]);
            assert_eq!(record.fields[1].start.offset, 10);
            assert!(reader.next_record(&control()).unwrap().is_none());
            assert_eq!(reader.position().offset, input.len() as u64);
        }
    }

    #[test]
    fn real_eight_kib_buffer_crosses_multibyte_crlf_and_doubled_quote() {
        let mut input = b"\"".to_vec();
        input.extend(std::iter::repeat_n(b'a', 8189));
        input.extend_from_slice("中".as_bytes()); // codepoint straddles the 8192-byte read boundary
        input.extend_from_slice(b"\r\n\"\"tail\"\n");
        let record = &parse(&input).unwrap()[0];
        let value = &record.fields[0].text;
        assert_eq!(value.len(), 8189 + 3 + 2 + 1 + 4);
        assert!(value.ends_with("中\r\n\"tail"));
        assert_eq!(record.fields[0].start.offset, 0);
    }

    #[test]
    fn utf8_validation_waits_for_record_boundary_and_identifies_first_bad_byte() {
        let (at, kind) = issue(parse(b"a,\xff\n").unwrap_err());
        assert_eq!((at.offset, at.field, kind), (2, 2, CsvIssue::InvalidUtf8));
        let (at, kind) = issue(parse(b"\"\xff").unwrap_err());
        assert_eq!((at.offset, kind), (2, CsvIssue::UnclosedQuote));
        let mut reader = CsvReader::new(Cursor::new(b"ok\n\xff\n\"a\" x".as_slice()));
        assert_eq!(texts(&reader.next_record(&control()).unwrap().unwrap()), ["ok"]);
        assert_eq!(issue(reader.next_record(&control()).unwrap_err()).1, CsvIssue::InvalidUtf8);
    }

    struct Spy<R> { reader: R, dropped: Arc<AtomicBool> }
    impl<R: Read> Read for Spy<R> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> { self.reader.read(buf) }
    }
    impl<R> Drop for Spy<R> {
        fn drop(&mut self) { self.dropped.store(true, Ordering::SeqCst); }
    }
    #[test]
    fn cancellation_deadline_priority_and_owner_drop() {
        let token = Arc::new(AtomicBool::new(true));
        let signal = Arc::new(AtomicBool::new(false));
        let mut reader = CsvReader::new(Spy { reader: Cursor::new(b"x"), dropped: signal.clone() });
        let control = CsvControl { cancel: Some(token), deadline: Some(Instant::now() - Duration::from_secs(1)) };
        assert!(matches!(reader.next_record(&control), Err(CsvReadError::Cancelled)));
        reader.finish();
        assert!(signal.load(Ordering::SeqCst));
        let mut reader = CsvReader::new(Cursor::new(b"x"));
        assert!(matches!(reader.next_record(&CsvControl {
            cancel: None, deadline: Some(Instant::now() - Duration::from_secs(1)),
        }), Err(CsvReadError::Deadline)));
    }

    #[test]
    fn mid_scan_cancel_is_observed_inside_buffer() {
        let token = Arc::new(AtomicBool::new(false));
        struct TurnOn { token: Arc<AtomicBool>, read_once: bool }
        impl Read for TurnOn {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                if self.read_once { return Ok(0); }
                self.read_once = true;
                buf.fill(b'x');
                self.token.store(true, Ordering::SeqCst);
                Ok(buf.len())
            }
        }
        let mut reader = CsvReader::new(TurnOn { token: token.clone(), read_once: false });
        assert!(matches!(reader.next_record(&CsvControl { cancel: Some(token), deadline: None }),
            Err(CsvReadError::Cancelled)));
        assert_eq!(reader.position().offset, 8192, "poll after the buffered 8192nd raw byte");
    }

    #[test]
    fn logical_raw_limit_spans_physical_lines_in_quotes() {
        let mut raw = Vec::with_capacity(CSV_MAX_RECORD_BYTES + 1);
        raw.push(b'"');
        raw.extend(std::iter::repeat_n(b'a', CSV_MAX_RECORD_BYTES - 3));
        raw.push(b'\n');
        raw.push(b'"');
        assert_eq!(raw.len(), CSV_MAX_RECORD_BYTES);
        assert_eq!(parse(&raw).unwrap()[0].fields[0].text.len(), CSV_MAX_RECORD_BYTES - 2);
        raw.insert(raw.len()-1, b'b');
        let (at, kind) = issue(parse(&raw).unwrap_err());
        assert_eq!((kind, at.offset), (CsvIssue::RecordLimit, CSV_MAX_RECORD_BYTES as u64));
    }

    #[test]
    fn read_fault_and_format_error_release_spy_and_keep_first_error() {
        struct FailRead { stage: usize }
        impl Read for FailRead {
            fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
                self.stage += 1;
                if self.stage == 1 { buf[0] = b'a'; Ok(1) }
                else { Err(io::Error::other("injected read failure")) }
            }
        }
        let dropped = Arc::new(AtomicBool::new(false));
        let mut reader = CsvReader::new(Spy { reader: FailRead { stage: 0 }, dropped: dropped.clone() });
        match reader.next_record(&control()) {
            Err(CsvReadError::Io { operation, message }) => {
                assert_eq!(operation, "read");
                assert!(message.contains("injected read failure"));
            }
            other => panic!("unexpected read result {other:?}"),
        }
        assert!(!dropped.load(Ordering::SeqCst));
        reader.finish();
        assert!(dropped.load(Ordering::SeqCst));

        let dropped = Arc::new(AtomicBool::new(false));
        let mut reader = CsvReader::new(Spy { reader: Cursor::new(b"a\""), dropped: dropped.clone() });
        let (at, kind) = issue(reader.next_record(&control()).unwrap_err());
        assert_eq!((at.offset, kind), (1, CsvIssue::QuoteInBare));
        drop(reader);
        assert!(dropped.load(Ordering::SeqCst));
        let dropped = Arc::new(AtomicBool::new(false));
        let mut reader = CsvReader::new(Spy { reader: Cursor::new(b""), dropped: dropped.clone() });
        assert!(reader.next_record(&control()).unwrap().is_none());
        reader.finish();
        assert!(dropped.load(Ordering::SeqCst));
    }

    #[test]
    fn open_preflight_rejects_nul_and_nonregular_and_reads_real_file() {
        let control = control();
        match CsvReader::<std::fs::File>::open("bad\0path", &control) {
            Err(CsvReadError::Io { operation, message }) => {
                assert_eq!(operation, "请求校验");
                assert_eq!(message, "无效 CSV 路径");
            }
            _ => panic!("NUL path should be rejected"),
        }
        let root = std::env::current_dir().unwrap();
        assert!(matches!(CsvReader::<std::fs::File>::open(root.to_str().unwrap(), &control),
            Err(CsvReadError::NotRegular)));
        let path = root.join("Temp/T30/csv-reader-real.csv");
        std::fs::write(&path, b"head\nvalue\n").unwrap();
        let mut reader = CsvReader::<std::fs::File>::open(path.to_str().unwrap(), &control).unwrap();
        assert_eq!(texts(&reader.next_record(&control).unwrap().unwrap()), ["head"]);
        assert_eq!(texts(&reader.next_record(&control).unwrap().unwrap()), ["value"]);
        assert!(reader.next_record(&control).unwrap().is_none());
        reader.finish();
        std::fs::remove_file(path).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn windows_live_host_exclusive_open_proves_release_after_finish() {
        use std::os::windows::fs::OpenOptionsExt;
        let path = std::env::current_dir().unwrap().join("Temp/T30/csv-reader-share.csv");
        std::fs::write(&path, b"x\n").unwrap();
        let mut reader = CsvReader::<std::fs::File>::open(path.to_str().unwrap(), &control()).unwrap();
        assert_eq!(texts(&reader.next_record(&control()).unwrap().unwrap()), ["x"]);
        let exclusive = || std::fs::OpenOptions::new().read(true).share_mode(0).open(&path);
        assert!(exclusive().is_err(), "live CSV handle must prevent exclusive reopen");
        reader.finish();
        let handle = exclusive().expect("finish must release before host exits");
        drop(handle);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn counter_overflow_at_comma_leaves_trigger_byte_and_all_counters_unchanged() {
        let mut reader = CsvReader::new(Cursor::new(b","));
        reader.pos.field = usize::MAX;
        let before = reader.position();
        assert_eq!(issue(reader.next_record(&control()).unwrap_err()),
            (before, CsvIssue::CounterOverflow));
        assert_eq!(reader.position(), before, "comma must remain unconsumed");
    }

    #[test]
    fn counter_overflow_controls_for_offset_column_line_and_record_boundaries() {
        for which in 0..3 {
            let mut reader = CsvReader::new(Cursor::new(if which == 2 { b"\n".as_slice() } else { b"x" }));
            match which {
                0 => reader.pos.offset = u64::MAX,
                1 => reader.pos.column = u64::MAX,
                _ => reader.pos.line = u64::MAX,
            }
            let before = reader.position();
            assert_eq!(issue(reader.next_record(&control()).unwrap_err()),
                (before, CsvIssue::CounterOverflow));
            assert_eq!(reader.position(), before);
        }
        for (bytes, expected_offset) in [(b"x\n".as_slice(), 1), (b"x".as_slice(), 1), (b"x\r\n".as_slice(), 2)] {
            let mut reader = CsvReader::new(Cursor::new(bytes));
            reader.pos.record = u64::MAX;
            assert_eq!(issue(reader.next_record(&control()).unwrap_err()).1, CsvIssue::CounterOverflow);
            assert_eq!(reader.position().offset, expected_offset);
        }
        let mut empty = CsvReader::new(Cursor::new(b""));
        empty.pos.record = u64::MAX;
        assert!(empty.next_record(&control()).unwrap().is_none(), "empty stream advances no record");
    }

    // Test-only allocation witness: cancellation/deadline begins during the first
    // one-byte decoded field allocation, never at scanner entry or a raw-byte poll.
    thread_local! {
        static DECODE_WITNESS: std::cell::RefCell<Option<DecodeWitness>> =
            const { std::cell::RefCell::new(None) };
    }
    // Global *size filter only*: no token/pointer/owned witness leaves the
    // allocating thread. Avoid entering destructor-bearing TLS for arbitrary
    // allocator calls (notably during Windows TLS runtime initialization).
    static RECORD_WITNESSES: AtomicUsize = AtomicUsize::new(0);
    const RECORD_ALLOCATION_SIZE: usize = 257;
    enum WitnessTrigger {
        Cancel(Arc<AtomicBool>),
        Deadline(Instant),
        // Both stop conditions become true at the same allocation; the consumer's
        // cancel-first check must then report Cancelled (priority witness).
        CancelAndDeadline { token: Arc<AtomicBool>, deadline: Instant },
        // Set cancel, announce the hit, then spin until the observing thread has
        // finished its check. Used to hold the builtin inside the live call.
        CancelAndPause { token: Arc<AtomicBool>, entered: Arc<AtomicBool>, release: Arc<AtomicBool> },
    }
    struct DecodeWitness {
        trigger: WitnessTrigger,
        copies: usize,
        target_size: usize,
        // Fire only on the Nth matching allocation (1 = first). `usize::MAX`
        // turns the guard into a pure counter and never fires.
        trigger_at: usize,
    }
    pub(crate) struct WitnessGuard {
        // A guard must always disarm on the thread that armed it.
        _not_send: std::marker::PhantomData<std::rc::Rc<()>>,
        target_size: usize,
    }
    impl WitnessGuard {
        fn arm(trigger: WitnessTrigger) -> Self {
            Self::arm_for_size(trigger, 1)
        }
        fn arm_for_size(trigger: WitnessTrigger, target_size: usize) -> Self {
            Self::arm_for_size_at(trigger, target_size, 1)
        }
        fn arm_for_size_at(trigger: WitnessTrigger, target_size: usize, trigger_at: usize) -> Self {
            assert!(target_size == 1 || target_size == RECORD_ALLOCATION_SIZE);
            assert!(trigger_at >= 1, "trigger index is 1-based");
            DECODE_WITNESS.with(|cell| {
                let mut slot = cell.borrow_mut();
                assert!(slot.is_none(), "witness must be disarmed before rearming");
                *slot = Some(DecodeWitness { trigger, copies: 0, target_size, trigger_at });
            });
            if target_size == RECORD_ALLOCATION_SIZE {
                RECORD_WITNESSES.fetch_add(1, Ordering::Relaxed);
            }
            Self { _not_send: std::marker::PhantomData, target_size }
        }
        pub(crate) fn record_cancel_on_allocation(size: usize, token: Arc<AtomicBool>) -> Self {
            Self::arm_for_size(WitnessTrigger::Cancel(token), size)
        }
        pub(crate) fn record_deadline_on_allocation(size: usize, deadline: Instant) -> Self {
            Self::arm_for_size(WitnessTrigger::Deadline(deadline), size)
        }
        pub(crate) fn record_cancel_on_allocation_at(
            size: usize, token: Arc<AtomicBool>, trigger_at: usize,
        ) -> Self {
            Self::arm_for_size_at(WitnessTrigger::Cancel(token), size, trigger_at)
        }
        pub(crate) fn record_deadline_on_allocation_at(
            size: usize, deadline: Instant, trigger_at: usize,
        ) -> Self {
            Self::arm_for_size_at(WitnessTrigger::Deadline(deadline), size, trigger_at)
        }
        // Fires cancel and then waits until `deadline` passes, so both reasons are
        // true at the same event; callers assert the cancel-first precedence.
        pub(crate) fn record_cancel_and_deadline_on_allocation(
            size: usize, token: Arc<AtomicBool>, deadline: Instant, trigger_at: usize,
        ) -> Self {
            Self::arm_for_size_at(
                WitnessTrigger::CancelAndDeadline { token, deadline }, size, trigger_at)
        }
        // Fires cancel, signals `entered`, and blocks the allocating thread until
        // `release` is set. The caller uses the window to probe the live host.
        pub(crate) fn record_cancel_and_pause_on_allocation(
            size: usize, token: Arc<AtomicBool>, entered: Arc<AtomicBool>,
            release: Arc<AtomicBool>, trigger_at: usize,
        ) -> Self {
            Self::arm_for_size_at(
                WitnessTrigger::CancelAndPause { token, entered, release }, size, trigger_at)
        }
        pub(crate) fn copies(&self) -> usize {
            DECODE_WITNESS.with(|cell| cell.borrow().as_ref().unwrap().copies)
        }
    }
    impl Drop for WitnessGuard {
        fn drop(&mut self) {
            // try_with also works when unwinding; TLS teardown does not panic here.
            let _ = DECODE_WITNESS.try_with(|cell| {
                if let Ok(mut slot) = cell.try_borrow_mut() { slot.take(); }
            });
            if self.target_size == RECORD_ALLOCATION_SIZE {
                RECORD_WITNESSES.fetch_sub(1, Ordering::Relaxed);
            }
        }
    }
    fn witness_is_armed() -> bool {
        DECODE_WITNESS.try_with(|cell| cell.try_borrow().is_ok_and(|slot| slot.is_some()))
            .unwrap_or(false)
    }
    struct DecodeAllocationWitness;
    #[global_allocator]
    static DECODE_ALLOCATOR: DecodeAllocationWitness = DecodeAllocationWitness;
    unsafe impl GlobalAlloc for DecodeAllocationWitness {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            if layout.size() == 1 || (layout.size() == RECORD_ALLOCATION_SIZE
                && RECORD_WITNESSES.load(Ordering::Relaxed) != 0) {
                // TLS is const-initialized; never allocate or panic within this callback.
                // try_with/try_borrow_mut fail closed during teardown or re-entry.
                let _ = DECODE_WITNESS.try_with(|cell| {
                    if let Ok(mut slot) = cell.try_borrow_mut() {
                        if let Some(witness) = slot.as_mut().filter(|w| w.target_size == layout.size()) {
                            witness.copies = witness.copies.saturating_add(1);
                            if witness.copies != witness.trigger_at { return; }
                            match &witness.trigger {
                                WitnessTrigger::Cancel(token) => token.store(true, Ordering::SeqCst),
                                WitnessTrigger::Deadline(deadline) => {
                                    while Instant::now() < *deadline { std::thread::yield_now(); }
                                }
                                WitnessTrigger::CancelAndDeadline { token, deadline } => {
                                    token.store(true, Ordering::SeqCst);
                                    while Instant::now() < *deadline { std::thread::yield_now(); }
                                }
                                WitnessTrigger::CancelAndPause { token, entered, release } => {
                                    token.store(true, Ordering::SeqCst);
                                    entered.store(true, Ordering::SeqCst);
                                    while !release.load(Ordering::SeqCst) { std::thread::yield_now(); }
                                }
                            }
                        }
                    }
                });
            }
            System.alloc(layout)
        }
        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) { System.dealloc(ptr, layout) }
    }

    #[test]
    fn decoded_field_loop_polls_cancel_and_deadline_before_copying_8193_more_fields() {
        let mut bytes = b"x,".repeat(16_384);
        bytes.extend_from_slice(b"x\n");
        for deadline_case in [false, true] {
            let token = Arc::new(AtomicBool::new(false));
            let deadline = Instant::now() + Duration::from_secs(2);
            let control = CsvControl {
                deadline: deadline_case.then_some(deadline),
                cancel: (!deadline_case).then_some(token.clone()),
            };
            let mut reader = CsvReader::new(Cursor::new(&bytes));
            let guard = WitnessGuard::arm(if deadline_case {
                WitnessTrigger::Deadline(deadline)
            } else { WitnessTrigger::Cancel(token.clone()) });
            let result = reader.next_record(&control);
            let copies = guard.copies();
            drop(guard);
            assert!(copies > 0, "must inject inside decode");
            assert!(copies <= 8192, "decoded {copies} fields after injected stop");
            assert!(matches!(result, Err(CsvReadError::Deadline)) == deadline_case);
            assert!(matches!(result, Err(CsvReadError::Cancelled)) != deadline_case);
            reader.finish();
        }
    }

    #[test]
    fn first_format_error_survives_later_cancel_and_cleanup() {
        struct CancelOnRead { token: Arc<AtomicBool>, bytes: Cursor<&'static [u8]> }
        impl Read for CancelOnRead {
            fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
                let n = self.bytes.read(out)?;
                self.token.store(true, Ordering::SeqCst);
                Ok(n)
            }
        }
        let token = Arc::new(AtomicBool::new(false));
        let dropped = Arc::new(AtomicBool::new(false));
        let mut reader = CsvReader::new(Spy {
            reader: CancelOnRead { token: token.clone(), bytes: Cursor::new(b"a\"") },
            dropped: dropped.clone(),
        });
        // The initial read activates cancellation, but the format error is reached
        // before any subsequent scheduled poll and must not be replaced on finish.
        let (at, kind) = issue(reader.next_record(&CsvControl {
            cancel: Some(token.clone()), deadline: None,
        }).unwrap_err());
        assert!(token.load(Ordering::SeqCst));
        assert_eq!((at.offset, kind), (1, CsvIssue::QuoteInBare));
        reader.finish();
        assert!(dropped.load(Ordering::SeqCst));
    }

    #[test]
    fn foreign_thread_one_byte_allocation_does_not_arm_decode_witness() {
        let token = Arc::new(AtomicBool::new(false));
        let guard = WitnessGuard::arm(WitnessTrigger::Cancel(token.clone()));
        assert_eq!(guard.copies(), 0);
        std::thread::spawn(|| unsafe {
            let layout = Layout::from_size_align(1, 1).unwrap();
            let p = std::alloc::alloc(layout);
            assert!(!p.is_null());
            let p = std::hint::black_box(p);
            std::ptr::write_volatile(p, 7);
            assert_eq!(std::ptr::read_volatile(p), 7);
            std::alloc::dealloc(p, layout);
        }).join().unwrap();
        assert_eq!(guard.copies(), 0, "another thread cannot touch the owner's witness");
        assert!(!token.load(Ordering::SeqCst));
        drop(guard);
        assert!(!witness_is_armed());
    }

    #[test]
    fn witness_guard_disarms_normally_and_on_unwind_without_residual_allocations() {
        let token = Arc::new(AtomicBool::new(false));
        let guard = WitnessGuard::arm(WitnessTrigger::Cancel(token.clone()));
        unsafe {
            let layout = Layout::from_size_align(1, 1).unwrap();
            let p = std::hint::black_box(std::alloc::alloc(layout));
            assert!(!p.is_null());
            std::ptr::write_volatile(p, 9);
            assert_eq!(std::ptr::read_volatile(p), 9);
            std::alloc::dealloc(p, layout);
        }
        assert!(guard.copies() >= 1, "owner thread allocation must be observed");
        assert!(token.load(Ordering::SeqCst));
        drop(guard);
        assert!(!witness_is_armed());
        let new_token = Arc::new(AtomicBool::new(false));
        let caught = std::panic::catch_unwind({
            let new_token = new_token.clone();
            move || {
                let _guard = WitnessGuard::arm(WitnessTrigger::Cancel(new_token));
                panic!("intentional test-only unwind");
            }
        });
        assert!(caught.is_err());
        assert!(!witness_is_armed());
        unsafe {
            let layout = Layout::from_size_align(1, 1).unwrap();
            let p = std::hint::black_box(std::alloc::alloc(layout));
            assert!(!p.is_null());
            std::ptr::write_volatile(p, 11);
            assert_eq!(std::ptr::read_volatile(p), 11);
            std::alloc::dealloc(p, layout);
        }
        assert!(!new_token.load(Ordering::SeqCst), "disarmed witness must leave no effect");
    }
}
