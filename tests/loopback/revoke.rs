use std::io;

use evdevil::{
    Evdev,
    event::{Rel, RelEvent},
};

use crate::Tester;

#[test]
fn revoke() -> io::Result<()> {
    let t = Tester::get();
    let dev = t.evdev();
    let dev2 = Evdev::open(&t.evdev_path)?;
    assert!(!dev.is_readable()?);
    assert!(!dev2.is_readable()?);

    // After revocation, dev2 shouldn't receive any events anymore
    dev2.revoke()?;
    assert!(!dev.is_readable()?);
    assert!(dev2.is_readable()?); // should have set POLLERR or POLLHUP

    dev2.block_until_readable()?; // should return immediately

    t.uinput
        .write_events(&[RelEvent::new(Rel::DIAL, 1).into()])?;

    assert!(dev.is_readable()?);

    // Further uses of `dev2` (via `write` or `ioctl`) result in `ENODEV`.
    match dev2.revoke() {
        Err(e) => {
            assert_eq!(e.raw_os_error(), Some(libc::ENODEV));
        }
        e => panic!("unexpected result: {e:?}"),
    }

    while dev.is_readable()? {
        dev.raw_events().next().unwrap()?;
    }

    Ok(())
}
