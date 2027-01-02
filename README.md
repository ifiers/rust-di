# di

컴파일 시점에 연결을 검사하는 Rust DI 컨테이너다. `container!`로 컨테이너를 선언하고 `Provide`로 꺼낸다.

- **컴파일 시점 검사**: 등록하지 않은 타입을 꺼내거나, 같은 타입을 두 번 등록하거나, 인스턴스를 빠뜨리면 컴파일되지 않는다.
- **싱글턴만**: 등록한 `Arc` 하나를 모두가 나눠 쓴다.
- **의존 없음**: 표준 라이브러리만 쓴다. 절차 매크로도 없다.

인스턴스를 만들고 잇는 코드는 앱이 평범한 Rust로 쓴다. 생성자를 대신 불러 주지 않는다.

## 설치

crates.io에는 없다. git 태그로 받는다. crates.io의 `di`는 다른 crate다.

```toml
[dependencies]
di = { git = "https://github.com/ifiers/rust-di", tag = "v0.1.0" }
```

Rust 1.100 이상이 필요하다. `Cargo.lock`을 커밋하면 태그가 가리키는 커밋이 고정된다.

## 예

인사말을 만들어 출력하는 앱이다. `Greeter`는 시계와 출력을 포트(트레이트)로만 알고, 어느 구현을 쓸지는 `compose` 한 곳에서 정한다.

```rust
use std::sync::Arc;

use di::Provide;

// 포트
trait Clock: Send + Sync {
    fn hour(&self) -> u32;
}

trait Output: Send + Sync {
    fn line(&self, text: &str);
}

// 처리기: 포트를 생성자로 받는다
struct Greeter {
    clock: Arc<dyn Clock>,
    output: Arc<dyn Output>,
}

impl Greeter {
    fn new(clock: Arc<dyn Clock>, output: Arc<dyn Output>) -> Self {
        Self { clock, output }
    }

    fn greet(&self, name: &str) {
        let greeting = if self.clock.hour() < 12 {
            "good morning"
        } else {
            "hello"
        };
        self.output.line(&format!("{greeting}, {name}"));
    }
}

// 어댑터
struct FixedClock(u32);

impl Clock for FixedClock {
    fn hour(&self) -> u32 {
        self.0
    }
}

struct Stdout;

impl Output for Stdout {
    fn line(&self, text: &str) {
        println!("{text}");
    }
}

// 조립
di::container! {
    struct Container {
        output: dyn Output,
        greeter: Greeter,
    }
}

fn compose() -> Container {
    let clock = Arc::new(FixedClock(9));
    let output: Arc<dyn Output> = Arc::new(Stdout);
    Container {
        greeter: Arc::new(Greeter::new(clock, output.clone())),
        output,
    }
}

fn main() {
    let container = compose();

    let greeter: Arc<Greeter> = container.provide();
    greeter.greet("di");

    let output: Arc<dyn Output> = container.provide();
    output.line("bye");
}
```

```text
good morning, di
bye
```

## `Provide`를 쓰는 곳

`Provide`는 조립 지점과, 조립 지점에서 펼쳐지는 매크로를 위한 공개 API다. 처리기와 어댑터는 필요한 포트를 생성자로 받고, `Provide`나 컨테이너를 받지 않는다(서비스 로케이터 금지). 받으면 무엇에 기대는지가 시그니처에서 사라지고, 단위 시험에도 컨테이너가 필요해진다.

필드는 비공개라 선언한 모듈과 그 하위 모듈에서만 읽고 만들 수 있다. crate 루트에 선언하면 모든 모듈이 하위 모듈이라 막히는 곳이 없으므로, 막으려면 `mod composition` 같은 조립 모듈을 따로 두고 거기에 선언한다. 그래도 컨테이너 타입이 보이는 곳에서는 `Provide`로 꺼낼 수 있다. 꺼내기까지 막으려면 컨테이너를 조립 모듈 밖에 공개하지 않는다.

다른 crate의 매크로가 컨테이너에서 꺼내려면 `di::Provide<T>`를 요구하면 된다.

## 하지 않는 것

- 요청마다 새로 만드는 수명(scoped, transient). 요청마다 다른 값은 인자로 넘긴다.
- 생성자 자동 호출과 실행 중 등록.

까닭은 [ADR 0001](docs/adr/0001-standalone-compile-time-di.md)에 있다.

## 버전 규칙

- [Cargo SemVer 호환 지침](https://doc.rust-lang.org/cargo/reference/semver.html)을 따른다. 1.0 전에는 깨는 변경이 MINOR, 나머지가 PATCH다.
- 공개된 이름과 시그니처뿐 아니라 `container!`의 문법과 펼친 결과(비공개 `Arc<T>` 필드, 필드마다 `Provide` 구현, 구조체와 필드에 붙인 속성은 그 자리에 그대로 옮겨짐, 그 가운데 바로 적은 `#[cfg(..)]`와 `#[allow(..)]`, `#[expect(..)]`는 구현에도 걸림, 구현에서 `expect`는 `allow`로 바뀜)도 계약으로 본다. 구현에 걸리지 않는 경우는 [CHANGELOG](CHANGELOG.md)의 알려진 문제에 있다. `container!`는 `no_std` crate와 prelude가 없는 모듈에서도 펼쳐지지만, `di` 자신은 표준 라이브러리가 있는 타깃에서만 빌드된다.
- `#[doc(hidden)]`인 `__` 이름은 `container!`가 펼친 코드만 쓰는 것이라 계약이 아니다. 직접 쓰지 않는다.
- `rust-version`이나 `[dependencies]`를 바꾸면 새 버전을 낸다.
- 태그는 `v<MAJOR>.<MINOR>.<PATCH>`다. main에 병합한 뒤에만 달고, 단 태그는 옮기거나 지우지 않는다. 틀렸으면 다음 버전을 낸다.
- 바뀐 것은 [CHANGELOG](CHANGELOG.md)에 적고, 깨는 변경에는 옮기는 법을 적는다.

내는 순서: `Cargo.toml`의 `version`을 올리고(`cargo check`로 `Cargo.lock`도 맞춰 함께 커밋) CHANGELOG를 쓴 PR을 병합 → 로컬 main에서 `git pull --ff-only`로 병합 커밋을 받음(검사는 태그와 버전만 비교하므로 뒤처진 main에서도 통과한다) → 거기서 `scripts/check.ps1 -Tag v<버전>` 통과 → 그 커밋에 태그를 달고 push.

## 개발

Rust는 [rustup](https://rustup.rs)으로 깐다. 버전은 `rust-toolchain.toml`이 정한다.

```console
# Windows
powershell.exe -NoProfile -ExecutionPolicy Bypass -File scripts\check.ps1
# Linux, macOS (PowerShell 7)
pwsh scripts/check.ps1
```

버전 검사 → `cargo fmt --check` → `cargo clippy -D warnings` → `cargo test`(문서 시험과 이 README의 예 포함) → 문서 시험 한 번 더(컴파일 실패의 오류 코드 비교)를 차례로 돌리고, 모두 통과하면 끝 코드 0이다. 설계 결정은 [docs/adr/](docs/adr/README.md)에 있다.

## 라이선스

다음 두 라이선스 가운데 원하는 것을 골라 쓸 수 있다.

- Apache License 2.0 ([LICENSE-APACHE](LICENSE-APACHE) 또는 <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT 라이선스 ([LICENSE-MIT](LICENSE-MIT) 또는 <https://opensource.org/licenses/MIT>)

## 기여

따로 분명히 밝히지 않는 한, Apache-2.0 라이선스에 정의된 대로 이 저장소에 포함해 달라고 일부러 제출한 기여는 다른 조건 없이 위와 같이 이중으로 라이선스된다.
