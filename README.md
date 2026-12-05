A lightweight Rust CLI tool to check CPU feature flags and **`x86-64-v3`** microarchitecture support.

## Usage

* **Windows:** Simply double-click and run the `.exe` file.
* **Linux:** Make the binary executable (if needed) and run it in your terminal:
  ```bash
  chmod +x ./your_program_name
  ./your_program_name
  ```

## Architecture & Bitness

* **`x86`** — A family of CPU architectures (originally 32-bit).
* **`64` at the end (`x86-64` / `x86_64`)** — The 64-bit extension of this architecture (developed by AMD, hence also called `amd64` on Linux).
* **`x64`** — A shorthand for `x86-64` popularized by Windows. Technically, **`x86-64` = `x86_64` = `x64` = `amd64`**.

## Target Levels

Each new level includes all instructions from the previous ones:

| Level | Key Instructions | Supported CPUs |
| :--- | :--- | :--- |
| **`x86-64` (v1)** | SSE2 | **2003+** (Any 64-bit PC). Default standard in Rust. |
| **`x86-64-v2`** | SSE4.2, POPCNT | **2008+** (1st Gen Intel Core / AMD Bulldozer). |
| **`x86-64-v3`** | **AVX2, FMA, BMI1/2** | **2013–2015+** (Intel Haswell / all AMD Ryzen). The **sweet spot** for modern PCs. |
| **`x86-64-v4`** | **AVX-512** | **2017–2022+** (Intel Xeon / AMD Ryzen 7000+). *Not supported on 12th–14th Gen Intel Core.* |

## Building from Source

```bash
cargo build --release
```