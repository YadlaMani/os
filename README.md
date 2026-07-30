# os

## build

```
cargo build
```

## building bootimage

```
cargo bootimage
```

## running on a x86_64 machine with no os

```
qemu-system-x86_64 -drive format=raw,file=target/x86_64-os/debug/bootimage-os.bin
```
