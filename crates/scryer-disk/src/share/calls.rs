//! What is asked of a share, by kind.

/// One kind of request the disk service makes of a share. Each is one call
/// of the share client: one round trip for a name read, a rename, a link or
/// a removal, and more on the wire where a call says so.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ShareCall {
    /// The share's size and free room, which is also how its root is read.
    FreeSpace,
    /// What is at one name.
    Stat,
    /// Opening a folder's listing.
    List,
    /// The next reply of an open listing.
    ListMore,
    RemoveFile,
    RemoveFolder,
    ClearReadOnly,
    /// A rename that replaces what holds the name.
    RenameReplacing,
    /// A rename that refuses a name something holds.
    RenameOntoFreeName,
    HardLink,
    /// A folder, with its missing parents where they were asked for: at
    /// least one round trip a folder.
    CreateFolder,
    /// A small file written whole: several round trips.
    WriteWhole,
    SetModified,
    OpenToRead,
    /// One range of an open file.
    ReadBytes,
    /// Starting a file that is written in chunks, under its temporary name.
    StartFile,
    /// One chunk of a file being written.
    WriteBytes,
    /// Flushing a written file and giving it its name.
    FinishFile,
    /// Opening a file and creating the new one the server copies it to:
    /// several round trips, none that carries the file's bytes.
    StartCopy,
    /// One part of a file, copied by the server: one round trip, or two
    /// where the first finds that the server takes less at once.
    CopyStep,
    /// Checking the lengths of a copy the server made and flushing it.
    FinishCopy,
    /// Removing the part-written file of a copy the server was making.
    AbortCopy,
}
