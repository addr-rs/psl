use psl::{List, Psl, Type};

#[test]
fn overlapping_wildcards_keep_the_shorter_match() {
    // Each name is matched by a wildcard even though it is also the parent
    // of a more specific rule whose final wildcard has no label to consume.
    let suffixes = [
        "ap-north-1.r.cloud.int.apple",
        "ap-south-1.r.cloud.int.apple",
        "ap-south-2.r.cloud.int.apple",
        "eu-central-1.r.cloud.int.apple",
        "eu-north-1.r.cloud.int.apple",
        "ex.futurecms.at",
        "in.futurecms.at",
        "mtls.run.app",
        "oci.customer-oci.com",
        "ocp.customer-oci.com",
        "ocs.customer-oci.com",
        "privatelink.snowflake.app",
        "r.cloud.int.apple",
        "shared.atlassian-3p-us-gov-mod.com",
        "shared.atlassian-3p.com",
        "shared.atlassian-isolated-3p.com",
        "svc.firenet.ch",
        "teams.replit.dev",
        "us-central-1.r.cloud.int.apple",
        "us-central-2.r.cloud.int.apple",
        "us-east-1.r.cloud.int.apple",
        "us-east-2.r.cloud.int.apple",
        "us-west-1.r.cloud.int.apple",
        "us-west-2.r.cloud.int.apple",
        "us-west-3.r.cloud.int.apple",
    ];
    for suffix in suffixes {
        assert_case(suffix, suffix, None, Type::Private);
    }
}

#[test]
fn wildcard_bases_more_specific_rules_and_exceptions_keep_their_meaning() {
    for (name, suffix, domain, typ) in [
        ("run.app", "app", Some("run.app"), Type::Icann),
        ("foo.mtls.run.app", "foo.mtls.run.app", None, Type::Private),
        (
            "tenant.foo.mtls.run.app",
            "foo.mtls.run.app",
            Some("tenant.foo.mtls.run.app"),
            Type::Private,
        ),
        ("foo.ck", "foo.ck", None, Type::Icann),
        ("www.ck", "ck", Some("www.ck"), Type::Icann),
        ("a.www.ck", "ck", Some("www.ck"), Type::Icann),
        ("city.kobe.jp", "kobe.jp", Some("city.kobe.jp"), Type::Icann),
        (
            "foo.blogspot.com",
            "blogspot.com",
            Some("foo.blogspot.com"),
            Type::Private,
        ),
    ] {
        assert_case(name, suffix, domain, typ);
    }
}

fn assert_case(name: &str, suffix: &str, domain: Option<&str>, typ: Type) {
    for final_dot in ["", "."] {
        let input = format!("{}{}", name, final_dot);
        let expected_suffix = format!("{}{}", suffix, final_dot);
        let expected_domain = domain.map(|domain| format!("{}{}", domain, final_dot));
        let found_suffix = List.suffix(input.as_bytes()).unwrap();
        assert_eq!(
            found_suffix.as_bytes(),
            expected_suffix.as_bytes(),
            "{}",
            input
        );
        assert_eq!(found_suffix.typ(), Some(typ), "{}", input);
        assert_eq!(
            List.domain(input.as_bytes()).map(|value| value.as_bytes()),
            expected_domain.as_deref().map(str::as_bytes),
            "{}",
            input
        );
        #[cfg(feature = "helpers")]
        {
            assert_eq!(psl::suffix_str(&input), Some(suffix), "{}", input);
            assert_eq!(psl::domain_str(&input), domain, "{}", input);
        }
    }
}
