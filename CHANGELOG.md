# Changelog

버전 규칙은 [README](README.md#버전-규칙)에 있다.

## 0.1.0

첫 버전. 싱글턴 컨테이너를 선언하는 `container!`와 꺼내기 트레이트 `Provide`.

라이선스는 MIT 또는 Apache-2.0이다(쓰는 쪽이 고른다).

알려진 문제:

- `container!`의 필드에 `#[cfg(..)]`를 붙이면, 그 조건이 꺼진 빌드가 "no field"(E0609)로 컴파일되지 않는다. 필드 대신 컨테이너 선언을 통째로 `#[cfg]`로 나누면 된다.
