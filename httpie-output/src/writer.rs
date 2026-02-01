use std::io::{self, IsTerminal, Write};

/// Writer for formatting and outputting HTTP request/response data
pub struct OutputWriter {
    #[allow(dead_code)]
    colorize: bool,
    verbose: bool,
}

impl OutputWriter {
    pub fn new(colorize: bool) -> Self {
        Self {
            colorize,
            verbose: false,
        }
    }

    pub fn with_verbose(mut self, verbose: bool) -> Self {
        self.verbose = verbose;
        self
    }

    /// Write a request to stdout
    pub fn write_request(&self, request_text: &str) -> io::Result<()> {
        let mut stdout = io::stdout();
        stdout.write_all(request_text.as_bytes())?;
        stdout.flush()
    }

    /// Write a response to stdout
    pub fn write_response(
        &self,
        status: u16,
        headers: &[(String, String)],
        body: &[u8],
    ) -> io::Result<()> {
        let mut stdout = io::stdout();

        // Add separator between request and response when in verbose mode and stdout is redirected
        if self.verbose && !stdout.is_terminal() {
            writeln!(stdout)?;
            writeln!(stdout)?;
        }

        // Status line
        writeln!(stdout, "HTTP/1.1 {}", status)?;

        // Headers
        for (key, value) in headers {
            writeln!(stdout, "{}: {}", key, value)?;
        }

        // Empty line between headers and body
        writeln!(stdout)?;

        // Body
        stdout.write_all(body)?;
        stdout.flush()
    }

    /// Write metadata (like elapsed time)
    pub fn write_meta(&self, meta_text: &str) -> io::Result<()> {
        let mut stdout = io::stdout();
        writeln!(stdout)?;
        writeln!(stdout, "{}", meta_text)?;
        stdout.flush()
    }
}

impl Default for OutputWriter {
    fn default() -> Self {
        Self::new(false)
    }
}
