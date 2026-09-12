# Maintainer: Alihan <https://github.com/Padrosum/holyp>
pkgname=holyp
pkgver=1.10.0
pkgrel=1
pkgdesc="HolyC bytecode VM for GNU/Linux (Veronica)"
arch=('x86_64' 'aarch64')
url="https://github.com/Padrosum/holyp"
license=('GPL-3.0-or-later')
depends=('gcc-libs')
makedepends=('cargo')
source=("$pkgname-$pkgver.tar.gz::$url/archive/refs/tags/v$pkgver.tar.gz")
sha256sums=('SKIP')

build() {
  cd "$srcdir/holyp-$pkgver"
  cargo build --release --locked
}

check() {
  cd "$srcdir/holyp-$pkgver"
  cargo test --release --locked
}

package() {
  cd "$srcdir/holyp-$pkgver"
  install -Dm755 target/release/holyp "$pkgdir/usr/bin/holyp"
  install -Dm644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
  install -Dm644 share/man/man1/holyp.1 "$pkgdir/usr/share/man/man1/holyp.1"
  install -d "$pkgdir/usr/share/holyp"
  install -m644 prelude/*.HC "$pkgdir/usr/share/holyp/"
  install -Dm644 share/completions/holyp.bash \
    "$pkgdir/usr/share/bash-completion/completions/holyp"
  install -Dm644 share/completions/holyp.zsh \
    "$pkgdir/usr/share/zsh/site-functions/_holyp"
  install -Dm644 share/completions/holyp.fish \
    "$pkgdir/usr/share/fish/vendor_completions.d/holyp.fish"
}
