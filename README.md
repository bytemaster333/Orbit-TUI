# 🛰️ Orbit-TUI: The "Flight Control" Dashboard for Arbitrum Nodes

[![Rust](https://img.shields.io/badge/Made%20with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-MIT-blue?style=flat-square)](LICENSE)
[![Arbitrum](https://img.shields.io/badge/Network-Arbitrum-blue?style=flat-square&logo=arbitrum)](https://arbitrum.io/)

**Orbit-TUI** is a lightweight, zero-config, terminal-based monitoring tool designed specifically for **Arbitrum Nitro** node operators.

Running a node shouldn't require a DevOps degree or a heavy Prometheus + Grafana stack. Orbit-TUI provides a "Heads-Up Display" (HUD) for your node's health, syncing status, gas metrics, and network latency directly from your terminal.

## 🚀 Why Orbit-TUI?

Current monitoring solutions for Arbitrum nodes are often:
* **Heavy:** Require multiple Docker containers (Prometheus, Grafana, Node Exporter).
* **Complex:** Hard to configure for hobbyist operators or quick diagnostics.
* **Generic:** Not tailored to specific L2/L3 needs like Batch Poster balances.

**Orbit-TUI solves this by being:**
* **⚡ Blazing Fast:** Written in Rust using `Ratatui` and `Tokio`.
* **📦 Portable:** A single binary. No installation required.
* **🎯 Focused:** Shows exactly what an Arbitrum operator needs to see.

---

## ✨ Features (v0.1.0 MVP)

### 📊 Real-Time Monitoring
* **Block Height & Sync Status:** Instantly see if your node is lagging behind the chain.
* **Network Health:** Live **Latency (ms)** tracking and **Peer Count**.
* **L2 Gas Tracker:** Real-time gas price monitoring (in Gwei).
* **Logs Stream:** View critical node logs in a dedicated tab without leaving the dashboard.

### 🧪 Dual Mode
* **Mock Mode:** Test the UI with generated fake data (No node required).
* **Live Mode:** Connects to any standard Arbitrum Nitro RPC (Localhost or Remote).

---

## 🗺️ Roadmap (Vision)

We are building the ultimate "Command Center" for Arbitrum operators.

* **Phase 1: The Monitor (Current)** ✅
  * Basic metrics, TUI layout, and RPC integration.
* **Phase 2: The Accountant (Next Step)** 🚧
  * **L1 Batch Poster Watchdog:** Monitor the ETH balance of the Batch Poster wallet on L1. (Critical for avoiding chain halts).
  * **P&L Calculator:** Real-time tracking of L1 Calldata costs vs. L2 Fees collected.
* **Phase 3: The Operator (Future)** 🔮
  * **Sentinel Mode:** Webhook alerts (Discord/Slack) when the node falls behind or runs out of funds.
  * **Docker Management:** Restart/Prune node containers directly from the TUI.

---

## 🛠️ Installation & Usage

### Prerequisites
* [Rust & Cargo](https://www.rust-lang.org/tools/install) installed.

### Build form Source

```bash
git clone [https://github.com/bytemaster333/orbit-tui.git](https://github.com/bytemaster333/orbit-tui.git)
cd orbit-tui
cargo build --release
```

---

### 🏃‍♂️ How to Run

Option 1: Mock Mode (Demo) 🎲
Want to see how it looks without running a node? Use the mock flag.

```bash
cargo run -- --mock
```

Option 2: Live Test with Local Nitro Node 🐳
To test with real data, you can run a local Arbitrum devnet using Docker.

1- Start the Local Nitro Testnode:
(Requires Docker)

```bash
git clone -b release --recurse-submodules [https://github.com/OffchainLabs/nitro-testnode.git](https://github.com/OffchainLabs/nitro-testnode.git)
cd nitro-testnode
./test-node.bash --init
```

Your local node will start at http://localhost:8547.

2- Connect Orbit-TUI:

```bash
# We use a 1-second interval for real-time updates on local devnet
cargo run -- --rpc-url http://localhost:8547 --interval 1
```

---

### ⌨️ Controls

Tab ---> Switch between Overview and Logs tabs,
1 ---> Jump to Overview,
2 ---> Jump to Logs,
q ---> Quit the application,

---

### 🏗️ Architecture

Language: Rust 🦀

UI Framework: Ratatui

Async Runtime: Tokio

RPC Client: Reqwest / Serde

---

### 🤝 Contributing

Orbit-TUI is open-source software. We welcome contributions!

Fork the repository.

Create a feature branch (git checkout -b feature/amazing-feature).

Commit your changes.

Open a Pull Request.

---

### 📄 License
Distributed under the MIT License. See LICENSE for more information.
