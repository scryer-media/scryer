import assert from "node:assert/strict";
import { test } from "node:test";

import {
  GUEST_ACCOUNT,
  accountIsReady,
  chosenServer,
  parseServerAddress,
  serverLabel,
  shareInput,
} from "./network-share-setup.ts";

test("a plain name or address is the server", () => {
  assert.deepEqual(parseServerAddress(" nas.local "), {
    host: "nas.local",
    port: null,
    share: "",
  });
  assert.deepEqual(parseServerAddress("192.168.1.20:4445"), {
    host: "192.168.1.20",
    port: 4445,
    share: "",
  });
});

test("a pasted share address gives the server and the share", () => {
  const expected = { host: "nas", port: null, share: "Media" };
  assert.deepEqual(parseServerAddress("smb://nas/Media"), expected);
  assert.deepEqual(parseServerAddress("\\\\nas\\Media"), expected);
  assert.deepEqual(parseServerAddress("//nas/Media/films"), expected);
  assert.deepEqual(parseServerAddress("SMB://guest@nas:445/Media"), expected);
});

test("IPv6 addresses keep their colons", () => {
  assert.deepEqual(parseServerAddress("fe80::1"), {
    host: "fe80::1",
    port: null,
    share: "",
  });
  assert.deepEqual(parseServerAddress("smb://[fd00::2]:4445/Media"), {
    host: "fd00::2",
    port: 4445,
    share: "Media",
  });
});

test("nothing typed, or a port out of range, names no server", () => {
  assert.equal(parseServerAddress("  "), null);
  assert.equal(parseServerAddress("smb://"), null);
  assert.equal(parseServerAddress("nas:70000"), null);
  assert.equal(parseServerAddress("nas:0"), null);
});

test("a found server is reached at its address, the usual port unnamed", () => {
  const found = {
    name: "nas",
    address: "192.168.1.20",
    port: 445,
    workgroup: null,
    domain: null,
  };
  assert.deepEqual(chosenServer(found), { host: "192.168.1.20", port: null });
  assert.deepEqual(chosenServer({ ...found, port: 4445 }), {
    host: "192.168.1.20",
    port: 4445,
  });
});

test("a server is written with its port only off the usual one", () => {
  assert.equal(serverLabel({ host: "nas", port: null }), "nas");
  assert.equal(serverLabel({ host: "nas", port: 4445 }), "nas:4445");
  assert.equal(serverLabel({ host: "fd00::2", port: 4445 }), "[fd00::2]:4445");
});

test("a guest sends no account, whatever was typed before", () => {
  const typed = {
    guest: true,
    username: "sam",
    password: "secret",
    domain: "HOME",
    requireEncryption: true,
  };
  assert.deepEqual(shareInput({ host: "nas", port: null }, typed, " Media "), {
    host: "nas",
    port: null,
    share: "Media",
    username: "",
    password: "",
    domain: "",
    requireEncryption: true,
  });
});

test("an account needs a name; a guest needs nothing", () => {
  assert.equal(accountIsReady(GUEST_ACCOUNT), true);
  assert.equal(accountIsReady({ ...GUEST_ACCOUNT, guest: false }), false);
  assert.equal(
    accountIsReady({ ...GUEST_ACCOUNT, guest: false, username: "sam" }),
    true,
  );
});
