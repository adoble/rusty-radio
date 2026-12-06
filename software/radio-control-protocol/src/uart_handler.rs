//! Handles the low level communication over the UART connection between
//! the ui processor and the radio processor.
//!
//! ## Protocol Grammer
//! It effectively handles the following framing grammer for the protocol.
//!
//!
//!```ebnf
//! <send_command>   ::= <command> ":" <parameter_list> ";"
//! <parameter_list> ::= ( <parameter> ( <separator>  <parameter> )* )?
//! <command>        ::= <capital_letter> <capital_letter> <capital_letter>
//! <parameter>      ::= <utf8_string>
//! <capital_letter> ::= [A-Z]
//! <separator>      ::= ","
//! <positive_integer> ::= <digit>+
//! <digit>          ::= "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9"
//!
//!
//! <response>  ::= <acknowledge_response>  | <error_response>
//!
//! <acknowledge_response> ::= "ACK:"  <parameter_list> ";"
//!
//! <error_response> ::= "ERR:" <error_code> ";"
//!
//! <error_code> ::= <positive_integer>
//!
//!
//!
//! <utf8_string>   ::=  <utf8_char>*
//!
//! <utf8_char> ::= /* A set of UTF8_1 characters */
//!```

use embedded_io_async::{Read, Write}; // Import the Write trait
use heapless::{String, Vec};

#[allow(unused_imports)]
// use log::{debug, error, info};
use defmt::{debug, error, info};

pub mod command;
pub use command::Command;

mod error;
pub use error::UartHandlerError;

use crate::{Parameter, Parameters};

const FRAME_BUFFER_LEN: usize = 80;
const TERMINATOR: char = ';';

/// Sending and receiving of commands and reposnses using the framing grammer.
///
/// Instead of using a specific UART periperhal it uses the traits `embedded_io_async::{Read, Write}`.
/// In this way it can be used tested in a `std` environment,
pub struct UartHandler<'a, S, const MAX_PARAMETER_LEN: usize, const MAX_NUMBER_PARAMETERS: usize>
where
    S: Write + Read,
{
    serial: &'a mut S,
    framebuffer: [u8; FRAME_BUFFER_LEN],
}

impl<'a, S, const MAX_PARAMETER_LEN: usize, const MAX_NUMBER_PARAMETERS: usize>
    UartHandler<'a, S, MAX_PARAMETER_LEN, MAX_NUMBER_PARAMETERS>
where
    S: Write + Read,
{
    /// Crate a new uart handler using the serial interface specified.
    ///
    pub fn new(serial: &'a mut S) -> Self {
        Self {
            serial,
            framebuffer: [0; FRAME_BUFFER_LEN],
        }
    }

    /// Return a reference to the framebuffer
    pub fn framebuffer(&self) -> &[u8] {
        &self.framebuffer
    }

    /// Send a command over the serial interface to the receiver.
    ///
    /// This is used from the sender side of the interface.
    pub async fn send_command(
        &mut self,
        command: Command,
        parameters: Vec<String<MAX_PARAMETER_LEN>, MAX_NUMBER_PARAMETERS>,
    ) -> Result<(), S::Error> {
        debug!("Entered send_command");
        let cmd: [u8; 3] = (&command).into();
        debug!("Command is: {:?}", cmd);
        self.serial.write_all(&cmd).await?;
        debug!("Wrote command: {:?}", cmd);

        self.serial.write_all(b":").await?;

        for (index, param) in parameters.iter().enumerate() {
            self.serial.write_all(param.as_bytes()).await?;

            if index < parameters.len() - 1 {
                // Not at end so add a comma
                self.serial.write_all(b",").await?
            };
        }

        // Terminate
        self.serial.write_all(b";").await?;

        self.serial.flush().await?;

        Ok(())
    }

    /// Receive a response over the serial interfaces
    /// Any parameters contained in the response are placed in `parameters`.
    ///
    /// This is used from the sender side of the interface.
    pub async fn receive_response(
        &mut self,
        parameters: &mut Parameters,
    ) -> Result<(), UartHandlerError> {
        // TODO can not the parameters be sent back as part of the Result?
        // TODO what happens if less than 4 characters are sent back?
        debug!("Entered receive_response");

        self.receive_frame().await?;

        debug!("receive_response: received frame");

        // Find in the frame the response. It may not neccesarily be the first
        // three characters if the radio is sending back other data
        let start_position = self
            .framebuffer()
            .windows(4)
            .position(|s| s == b"ACK:" || s == b"ERR:")
            .ok_or(UartHandlerError::ResponseNotFound)?;

        let end_position = self
            .framebuffer
            .iter()
            .position(|&c| c == TERMINATOR as u8)
            .ok_or(UartHandlerError::ResponseNotFound)?;

        // Extract the whole response. The terminator is guaranteed by the framebuffer to be the last character.
        let response_str = &self.framebuffer[start_position..end_position + 1];

        // Extract the command
        let command_str = &response_str[0..4];

        let no_parameters = response_str[4..response_str.len() - 1].is_empty();

        // Extract the parameters
        if !no_parameters {
            let parameter_strs = response_str[4..response_str.len() - 1].split(|c: &u8| c == &b',');

            for parameter_str in parameter_strs {
                let s = str::from_utf8(parameter_str)?;
                let mut param = Parameter::new();
                param
                    .push_str(s)
                    .map_err(|_| UartHandlerError::ParameterTooLarge)?;
                parameters
                    .push(param)
                    .map_err(|_| UartHandlerError::TooManyParameters)?;
            }
        }
        match command_str {
            b"ACK:" => Ok(()),
            b"ERR:" if no_parameters => Err(UartHandlerError::IllFormedReponse),
            b"ERR:" => match parameters[0].as_str() {
                "001" => Err(UartHandlerError::ClientCannotHandleCommand),
                _ => Err(UartHandlerError::ClientSentUnknownErrorCode),
            },
            _ => return Err(UartHandlerError::IllFormedReponse),
        }
    }

    /// Receives a frame which it places in the frame buffer. The number of bytes is returned.
    /// A frame is defined as a string of bytes until the terminator character is reached. The terminator
    /// is included in the frame buffer. No attempt is made to parse the framebuffer.
    /// A error occurs if the frame buffer overflows, i.e. no terminator has been detected.
    /// reading into a frame buffer before parsing is done as the serial connection may have a number of
    /// spurious charaters, especially during startup. This ensures that they are discarded. It may be
    /// that some characters starting a command are at the end of the framebuffer befire it overflows. In which
    /// case it is the responsibilty of the caller to retry sending the command.
    pub async fn receive_frame(&mut self) -> Result<usize, UartHandlerError> {
        debug!("Entered receive_frame");

        let mut len = 0usize;

        // Clear any data in the frame buffer
        self.framebuffer.fill(0);

        loop {
            // Overflow check happens before the write, so we never silently
            // drop a byte that *did* fit.
            if len >= self.framebuffer.len() {
                return Err(UartHandlerError::FrameBufferOverflow);
            }

            let mut byte = [0u8; 1];
            self.serial.read_exact(&mut byte).await?; // .map_err(|_| UartHandlerError::ReadError)?;

            debug!("Read response: {}: {}", len, char::from(byte[0]));

            self.framebuffer[len] = byte[0];
            len += 1;

            // /* DEBUG  */
            // debug!("framebuffer:");
            // let v = Vec::<u8, 60>::from_slice(&self.framebuffer);
            // debug!("vector: {:?}", v);
            // let v = v.unwrap();

            // let dbg_str: String<60> = String::from_utf8(v).unwrap();

            // debug!("{}", dbg_str);

            // /* END DEBUG */
            if byte[0] == TERMINATOR as u8 {
                return Ok(len);
            }
        }
    }

    /// Send an acknowledge back to the sender with any parameters.
    ///
    /// This is used from the receiver side of the interface
    pub async fn send_acknowledge(
        &mut self,
        parameters: &Vec<String<MAX_PARAMETER_LEN>, MAX_NUMBER_PARAMETERS>,
    ) -> Result<(), S::Error> {
        self.serial.write_all(b"ACK:").await?;

        for (index, param) in parameters.iter().enumerate() {
            self.serial.write_all(param.as_bytes()).await?;

            if index < parameters.len() - 1 {
                // Not at end so add a comma
                self.serial.write_all(b",").await?
            };
        }

        // Terminate
        self.serial.write_all(b";").await?;

        self.serial.flush().await?;

        Ok(())
    }

    /// Send an error back from the receiver with the error number
    pub async fn send_error(&mut self, error_number: u8) -> Result<(), S::Error> {
        self.serial.write_all(b"ERR:").await?;

        let mut s: String<20> = String::new();
        core::fmt::Write::write_fmt(&mut s, format_args!("{}", error_number)).ok();
        self.serial.write_all(s.as_bytes()).await?;

        self.serial.write_all(b";").await?;

        self.serial.flush().await?;

        Ok(())
    }

    pub async fn flush(&mut self) -> Result<(), S::Error> {
        self.serial.flush().await?;

        Ok(())
    }
}
