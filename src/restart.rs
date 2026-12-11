use crate::Prompter;
use serde::{Deserialize, Serialize};
use std::{
    io::{self, Read},
    net::Shutdown,
    os::{fd::OwnedFd, unix::net::UnixStream},
    process::{Command, Stdio},
    time::Duration,
};

pub const ARG: &str = "--resume-protected-session";

#[derive(Serialize, Deserialize)]
pub struct Session {
    pub script: String,
    pub editing: bool,
    #[serde(default)]
    pub plain_override: bool,
    pub text_size: f32,
    pub speed: f32,
    pub opacity: u8,
    pub position: f32,
    pub playing: bool,
}

pub fn relaunch(app: &Prompter) -> io::Result<()> {
    let (mut channel, child_end) = UnixStream::pair()?;
    channel.set_read_timeout(Some(Duration::from_secs(15)))?;
    channel.set_write_timeout(Some(Duration::from_secs(15)))?;
    let mut child = Command::new(std::env::current_exe()?)
        .arg(ARG)
        .stdin(Stdio::from(OwnedFd::from(child_end)))
        .spawn()?;
    let transfer = (|| {
        serde_json::to_writer(
            &mut channel,
            &Session {
                script: app.script.clone(),
                editing: app.editing,
                plain_override: app.plain_override,
                speed: app.speed,
                text_size: app.text_size,
                opacity: app.opacity,
                position: app.player.position,
                playing: app.player.playing,
            },
        )?;
        channel.shutdown(Shutdown::Write)?;
        let mut ready = [0u8];
        channel.read_exact(&mut ready)?;
        if ready != [1] {
            return Err(io::Error::other("restart failed"));
        }
        Ok(())
    })();
    if transfer.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    transfer
}

pub fn receive() -> io::Result<(Session, UnixStream)> {
    let fd = std::os::fd::AsFd::as_fd(&io::stdin()).try_clone_to_owned()?;
    let stream = UnixStream::from(fd);
    Ok((serde_json::from_reader(&stream)?, stream))
}
