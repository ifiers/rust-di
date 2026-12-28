//! `container!`는 `no_std` crate에서도 펼쳐진다. 그래서 이 파일은 `std`를 이름으로 쓰지 않는다.

#![no_std]

di::container! {
    struct Container {
        port: u16,
        name: str,
    }
}

#[test]
fn container_works_in_a_no_std_crate() {
    let container = Container {
        port: 7.into(),
        name: "di".into(),
    };

    assert_eq!(*di::Provide::<u16>::provide(&container), 7);
    assert_eq!(&*di::Provide::<str>::provide(&container), "di");
}
