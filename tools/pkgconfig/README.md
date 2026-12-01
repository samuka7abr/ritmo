# Stub de pkg-config do fontconfig (só desktop)

O build de desktop do Slint (`cargo run -p ritmo`) liga com a libfontconfig. Máquinas sem o pacote de desenvolvimento (`fontconfig-devel` / `libfontconfig-dev`) não têm o `fontconfig.pc` nem o link `libfontconfig.so`.

`.cargo/config.toml` aponta `PKG_CONFIG_PATH` para esta pasta. O `fontconfig.pc` daqui usa `lib/libfontconfig.so`, um link simbólico para a biblioteca de runtime do sistema (`/usr/lib64/libfontconfig.so.1` no Fedora).

Se o link não bater com a sua distro, recrie:

```sh
ln -sf "$(ldconfig -p | grep -m1 'libfontconfig.so.1 ' | awk '{print $NF}')" tools/pkgconfig/lib/libfontconfig.so
```

Com `fontconfig-devel` instalado, isto continua funcionando (é a mesma biblioteca). Não afeta o build Android.
