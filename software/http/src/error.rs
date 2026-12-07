use defmt::{Debug2Format, Format};

#[derive(Debug, Clone, PartialEq, Eq, Format)]
pub enum RequestError {
    /// Error when trying to convert a string to a fixed-size string.
    StringConversionError,
    /// Error when trying to push a string into a fixed-size string.
    StringPushError,
    /// Error when trying to create a new `RequestBuilder`.
    RequestBuilderCreationError,
}

#[derive(Debug, Clone, PartialEq, Eq, Format)]
pub enum ResponseError {
    /// Unexpected EOF
    UnexpectedEof,

    /// Failed to parse headers
    // TODO Review as maybe this uses too much memory. Alternative
    // is to map the foreign enum to a string literal, which defmt interns,
    HeaderParse(#[defmt(Debug2Format)] httparse::Error),

    /// Failed to parse a URL
    //UrlParse(nourl::Error),
    UrlParse,

    /// Failed to convert header to string
    StringConversion(core::str::Utf8Error),

    /// Headers incomplete
    IncompleteHeaders,

    /// Buffer overflow
    BufferOverflow,
}

impl From<httparse::Error> for ResponseError {
    fn from(e: httparse::Error) -> ResponseError {
        ResponseError::HeaderParse(e)
    }
}

impl From<nourl::Error> for ResponseError {
    fn from(_e: nourl::Error) -> ResponseError {
        ResponseError::UrlParse
    }
}

impl From<core::str::Utf8Error> for ResponseError {
    fn from(e: core::str::Utf8Error) -> ResponseError {
        ResponseError::StringConversion(e)
    }
}
