use nu_experimental::PIPE_FAIL;
use nu_test_support::prelude::*;
use rstest::rstest;

// Pipefail is off, because its check would also report the failed external.
#[rstest]
#[case::external("export-env { fail }; 'continued'", "nu::shell::non_zero_exit_code")]
#[case::list_stream(
    "export-env { [1] | each { error make { msg: boom, code: 'my::code' } } }; 'continued'",
    "my::code"
)]
#[nu_test_support::test]
#[exp(PIPE_FAIL = false)]
#[deps(TESTBIN_FAIL)]
fn export_env_reports_errors_in_the_block_output(
    #[case] code: &str,
    #[case] error_code: &str,
) -> Result {
    test().run(code).expect_error_code_eq(error_code)
}

#[test]
#[exp(PIPE_FAIL)]
#[deps(TESTBIN_FAIL, TESTBIN_RELAY)]
fn export_env_checks_pipefail_on_earlier_externals() -> Result {
    test()
        .run("export-env { fail | relay }; 'continued'")
        .expect_error_code_eq("nu::shell::non_zero_exit_code")
}

#[test]
#[exp(PIPE_FAIL = false)]
#[deps(TESTBIN_FAIL, TESTBIN_RELAY)]
fn export_env_ignores_earlier_failure_without_pipefail() -> Result {
    test()
        .run("export-env { fail | relay }; 'continued'")
        .expect_value_eq("continued")
}

#[test]
#[deps(TESTBIN_FAIL)]
fn export_env_keeps_the_environment_when_the_failure_is_ignored() -> Result {
    test()
        .run("export-env { $env.FOO = 'foo'; do -i { fail } }; $env.FOO")
        .expect_value_eq("foo")
}

/// An external whose output doesn't fit in the pipe buffer only exits once the output is read.
#[test]
#[exp(PIPE_FAIL)]
#[deps(TESTBIN_REPEAT_BYTES)]
fn export_env_reads_large_output_before_waiting_for_the_external() -> Result {
    test()
        .run("export-env { repeat_bytes 610a 100000 | lines }; 'continued'")
        .expect_value_eq("continued")
}
