// Port of GameErrorContext.hpp + GameErrorContext.cpp.

use crate::FileSystem;
use crate::Platform;

pub struct GameErrorContext {
    pub m_Buffer: Vec<u8>,
    pub m_BufferEnd: usize,
    pub m_Fatal: u8,
}

impl GameErrorContext {
    pub const fn new() -> Self {
        Self {
            m_Buffer: Vec::new(),
            m_BufferEnd: 0,
            m_Fatal: 0,
        }
    }

    pub fn ResetBuffer(&mut self) {
        self.m_Buffer.clear();
        self.m_BufferEnd = 0;
    }

    pub fn Log(&mut self, text: &str) {
        let bytes = text.as_bytes();
        let tmpBufferSize = bytes.len();
        if self.m_BufferEnd + tmpBufferSize < 0x1fff {
            if self.m_Buffer.len() < self.m_BufferEnd {
                self.m_Buffer.resize(self.m_BufferEnd, 0);
            }
            self.m_Buffer.extend_from_slice(bytes);
            self.m_BufferEnd += tmpBufferSize;
        }
    }

    pub fn Fatal(&mut self, text: &str) {
        self.Log(text);
        self.m_Fatal = 1;
    }

    pub fn Flush(&mut self) {
        if self.m_BufferEnd != 0 {
            self.Log("---------------------------------------------------------- \r\n");
            if self.m_Fatal != 0 {
                let text = String::from_utf8_lossy(&self.m_Buffer).into_owned();
                Platform::MessageBoxA(0, &text, "log", 0x10);
            }
            let data = self.m_Buffer.clone();
            FileSystem::WriteFile("./log.txt", &data, data.len() as u32);
        }
    }
}

pub static mut g_GameErrorContext: GameErrorContext = GameErrorContext::new();
