# Maintainer: Alihan <https://github.com/Padrosum/holyp>
pkgname=holyp
pkgver=1.6.0
pkgrel=1
pkgdesc="HolyC bytecode VM for GNU/Linux"
arch=('x86_64' 'aarch64')
url="https://github.com/Padrosum/holyp"
license=('GPL-3.0-or-later')
depends=('gcc-libs')
makedepends=('cargo')
source=("$pkgname-$pkgver.tar.gz::$url/archive/refs/heads/main.tar.gz")
sha256sums=('SKIP')

build() {
  cd "$srcdir/holyp-main"
  cargo build --release --locked
}

check() {
  cd "$srcdir/holyp-main"
  cargo test --release --locked
}

package() {
  cd "$srcdir/holyp-main"
  install -Dm755 target/release/holyp "$pkgdir/usr/bin/holyp"
  install -Dm644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
  install -Dm644 share/man/man1/holyp.1 "$pkgdir/usr/share/man/man1/holyp.1"
}
