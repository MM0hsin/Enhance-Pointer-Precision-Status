# EPP tool setup

## User Setup

1. Download Zip
2. Run epp-trap.exe

Open task bar tray and you will see a Red/Green Circle

>**NOTE**:
>
>**RED circle** = Enhance Pointer Precision is ON 
> 
>**GREEN circle** = Enhance Pointer Precision is OFF
>
> EEP = ON is bad hence indicator is RED

## Developer

### Prerequisites
1. Rust setup and installed with cargo

### Setup

Clone the repo
```bash
$ git clone https://github.com/MM0hsin/epp-tray.git
$ cd epp-trap
```

To build:
```bash
$ cargo build --release
$ cargo run
```

