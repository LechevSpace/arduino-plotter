use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct CLI {
    /// Serial device path, e.g. `/dev/ttyUSB0`,
    /// or use `DEVICE` env. variable to set this value.
    ///
    /// Apart from `/dev/ttyUSBx` your device might also be called `/dev/ttyACMx`,
    /// where `x` is the device number assigned by the Linux kernel.
    ///
    /// Defaults:
    /// - Linux: `/dev/ttyUSB0`
    #[arg(short, long, env = "DEVICE")]
    #[cfg_attr(target_os = "linux", arg(default_value = "/dev/ttyUSB0"))]
    pub device: Option<String>, 
    
    /// The port at which the WebSocket of the CLI should be established
    #[arg(short, long, env = "PORT", default_value = "3030")]
    pub port: u16,
}