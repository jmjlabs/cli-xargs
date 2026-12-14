use assert_cmd::Command;

#[test]
fn batches_arguments_with_max_args_and_replace() {
    Command::cargo_bin("cli-xargs")
        .unwrap()
        .args(["-n", "2", "echo"])
        .write_stdin("a b c\n")
        .assert()
        .success()
        .stdout("a b\nc\n");

    Command::cargo_bin("cli-xargs")
        .unwrap()
        .args(["-I", "{}", "echo", "item:{}"])
        .write_stdin("x\ny\n")
        .assert()
        .success()
        .stdout("item:x\nitem:y\n");
}
