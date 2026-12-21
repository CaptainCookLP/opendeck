'use strict';
// Minimaler WebSocket-Client (RFC 6455, nur Text-Frames) ohne Abhängigkeiten.
// OpenDeck verlangt Node >= 20, dort gibt es noch kein globales WebSocket.
const net = require('net');
const crypto = require('crypto');
const { EventEmitter } = require('events');

class WsClient extends EventEmitter {
  constructor(host, port) {
    super();
    this.buf = Buffer.alloc(0);
    this.open = false;
    this.sock = net.connect(port, host, () => {
      this.key = crypto.randomBytes(16).toString('base64');
      this.sock.write(
        `GET / HTTP/1.1\r\nHost: ${host}:${port}\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n` +
          `Sec-WebSocket-Key: ${this.key}\r\nSec-WebSocket-Version: 13\r\n\r\n`
      );
    });
    this.sock.on('data', (d) => this._onData(d));
    this.sock.on('error', (e) => this.emit('error', e));
    this.sock.on('close', () => {
      this.open = false;
      this.emit('close');
    });
  }

  _onData(d) {
    this.buf = Buffer.concat([this.buf, d]);
    if (!this.open) {
      const end = this.buf.indexOf('\r\n\r\n');
      if (end < 0) return;
      const head = this.buf.subarray(0, end).toString();
      if (!/^HTTP\/1\.1 101/.test(head)) return this.emit('error', new Error('Handshake fehlgeschlagen: ' + head.split('\r\n')[0]));
      this.buf = this.buf.subarray(end + 4);
      this.open = true;
      this.emit('open');
    }
    for (;;) {
      if (this.buf.length < 2) return;
      const b0 = this.buf[0];
      const b1 = this.buf[1];
      let len = b1 & 0x7f;
      let off = 2;
      if (len === 126) {
        if (this.buf.length < 4) return;
        len = this.buf.readUInt16BE(2);
        off = 4;
      } else if (len === 127) {
        if (this.buf.length < 10) return;
        len = Number(this.buf.readBigUInt64BE(2));
        off = 10;
      }
      if (this.buf.length < off + len) return;
      const payload = this.buf.subarray(off, off + len);
      this.buf = this.buf.subarray(off + len);
      const op = b0 & 0x0f;
      if (op === 0x1) {
        // Fragmentierte Nachrichten (FIN=0) sendet OpenDeck nicht.
        this.emit('message', payload.toString('utf8'));
      } else if (op === 0x8) {
        this.sock.end();
      } else if (op === 0x9) {
        this._send(0xa, payload);
      }
    }
  }

  _send(op, payload) {
    const mask = crypto.randomBytes(4);
    let head;
    if (payload.length < 126) head = Buffer.from([0x80 | op, 0x80 | payload.length]);
    else if (payload.length < 65536) {
      head = Buffer.alloc(4);
      head[0] = 0x80 | op;
      head[1] = 0x80 | 126;
      head.writeUInt16BE(payload.length, 2);
    } else {
      head = Buffer.alloc(10);
      head[0] = 0x80 | op;
      head[1] = 0x80 | 127;
      head.writeBigUInt64BE(BigInt(payload.length), 2);
    }
    const masked = Buffer.from(payload);
    for (let i = 0; i < masked.length; i++) masked[i] ^= mask[i & 3];
    this.sock.write(Buffer.concat([head, mask, masked]));
  }

  send(text) {
    if (this.open) this._send(0x1, Buffer.from(text, 'utf8'));
  }

  close() {
    this.sock.destroy();
  }
}

module.exports = { WsClient };
