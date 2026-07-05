use std::process::{Command, Stdio};
use std::io::Write;

#[test]
fn test_hanoi_2_disks() {
    let mut child = Command::new("cargo")
        .args(["run", "--bin", "recursive"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to run recursive");

    child
        .stdin
        .as_mut()
        .unwrap()
        .write_all(b"2\n")
        .unwrap();

    let output = child.wait_with_output().unwrap();

    let stdout = String::from_utf8(output.stdout).unwrap();

    let expected = "\
3
1 2
1 3
2 3
";

    assert_eq!(stdout, expected);
}