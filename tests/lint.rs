//! 구조체와 필드에 붙인 `#[allow(..)]`와 `#[expect(..)]`는 `Provide` 구현에도 걸린다.
//! 걸리지 않으면 펼친 구현에서 `deprecated`가 나 이 파일이 컴파일되지 않는다.

#![deny(deprecated, unfulfilled_lint_expectations)]

use std::sync::Arc;

use di::Provide;

#[deprecated]
struct Old(u16);

di::container! {
    #[allow(deprecated)]
    struct AllowedOnStruct {
        old: Old,
    }
}

di::container! {
    struct AllowedOnField {
        #[allow(deprecated)]
        old: Old,
        // 구현에서는 `allow`가 된다. `expect` 그대로면 구현에서 나지 않는 lint가 경고로 남는다.
        #[expect(non_snake_case, reason = "이름은 필드에만 있다")]
        Port: u16,
    }
}

di::container! {
    struct ExpectedOnField {
        #[expect(deprecated)]
        old: Old,
    }
}

// 컨테이너나 필드를 `#[deprecated]`로 두면 펼친 구현도 그것을 쓰므로 `allow`를 함께 적는다.
di::container! {
    #[deprecated]
    #[allow(deprecated)]
    struct DeprecatedContainer {
        port: u16,
    }
}

di::container! {
    struct DeprecatedField {
        #[deprecated]
        #[allow(deprecated)]
        port: u16,
    }
}

#[test]
#[allow(deprecated)]
fn a_deprecated_container_or_field_is_provided_when_the_lint_is_allowed() {
    let container = DeprecatedContainer { port: Arc::new(1) };
    let field = DeprecatedField { port: Arc::new(2) };

    let from_container: Arc<u16> = container.provide();
    let from_field: Arc<u16> = field.provide();

    assert_eq!((*from_container, *from_field), (1, 2));
}

#[test]
#[allow(deprecated)]
fn a_deprecated_service_is_provided_when_the_lint_is_allowed() {
    let old = Arc::new(Old(7));
    let on_struct = AllowedOnStruct {
        old: Arc::clone(&old),
    };
    let on_field = AllowedOnField {
        old: Arc::clone(&old),
        Port: Arc::new(8),
    };
    let expected = ExpectedOnField { old };

    let from_struct: Arc<Old> = on_struct.provide();
    let from_field: Arc<Old> = on_field.provide();
    let from_expected: Arc<Old> = expected.provide();
    let port: Arc<u16> = on_field.provide();

    assert_eq!((from_struct.0, from_field.0, from_expected.0), (7, 7, 7));
    assert_eq!(*port, 8);
}
