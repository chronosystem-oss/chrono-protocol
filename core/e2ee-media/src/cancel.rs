/*
 * chrono-protocol
 * cancel.rs
 *
 * Created by Kimiharu Miyakoshi on 2026/10/24.
 * Copyright © 2003-2026 Chronosystem Co., Ltd.
 * SPDX-License-Identifier: MIT
 */

//! Cooperative cancellation between bounded IO calls. Never interrupts SDK crypto mid-operation.
use crate::{Error, Result};
use std::cell::{Cell, RefCell};
use std::io::{Read, Write};

pub struct Check<'a> {
    callback: RefCell<&'a mut dyn FnMut() -> bool>,
    cancelled: Cell<bool>,
}
impl<'a> Check<'a> {
    pub fn new(callback: &'a mut dyn FnMut() -> bool) -> Self {
        Self {
            callback: RefCell::new(callback),
            cancelled: Cell::new(false),
        }
    }
    pub fn check(&self) -> Result<()> {
        if self.cancelled.get() || (*self.callback.borrow_mut())() {
            self.cancelled.set(true);
            return Err(Error::Cancelled);
        }
        Ok(())
    }
    fn io(&self) -> std::io::Result<()> {
        self.check()
            .map_err(|_| std::io::Error::other("operation cancelled"))
    }
    pub fn translate<T>(&self, result: Result<T>) -> Result<T> {
        result.map_err(|error| {
            if self.cancelled.get() {
                Error::Cancelled
            } else {
                error
            }
        })
    }
}
pub struct Reader<'a, 'b, R> {
    pub inner: R,
    pub check: &'a Check<'b>,
}
impl<R: Read> Read for Reader<'_, '_, R> {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        self.check.io()?;
        self.inner.read(out)
    }
}
pub struct Writer<'a, 'b, W> {
    pub inner: W,
    pub check: &'a Check<'b>,
}
impl<W: Write> Write for Writer<'_, '_, W> {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.check.io()?;
        self.inner.write(bytes)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.check.io()?;
        self.inner.flush()
    }
}
