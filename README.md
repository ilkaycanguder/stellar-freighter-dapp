# Stellar Pulse

## Project Description

Stellar Pulse is a minimal web application that demonstrates integration with the Stellar ecosystem using the Freighter wallet. Users can connect their Freighter wallet, sign a message from the browser, and experience a simple, intentional flow without handling real funds.

The project focuses on **wallet connection** and **message signing** via `@stellar/freighter-api`. It does not use Soroban smart contracts or any backend service; all interaction is between the frontend and the user's wallet on Stellar Testnet.

## Features

- **Connect Freighter Wallet** – Detect and connect the Freighter browser extension; display connection status and shortened address in the UI.
- **Sign a message using Freighter** – Trigger a signing flow so the user can sign a message with their wallet (e.g. for a "pulse" or attestation).
- **Dark / Light mode** – Theme toggle with persistence (e.g. localStorage); default dark, optional light.
- **Minimalist and professional UI** – Clean layout, soft palette, card-based interaction, responsive design.
- **Stellar Testnet support** – All wallet and signing flows target Stellar Testnet only; no mainnet or real funds.

## Tech Stack

- **Next.js** – React framework (App Router).
- **TypeScript** – Typed JavaScript.
- **Tailwind CSS** – Utility-first styling.
- **@stellar/freighter-api** – Wallet detection, connection, and message signing.
- **Stellar Testnet** – Network for development and demos.

## Prerequisites

Before running or developing the project, ensure you have:

- **Node.js** – LTS version (e.g. 18.x or 20.x).
- **npm** or **yarn** – Package manager.
- **Freighter Wallet** – Browser extension ([Freighter](https://www.freighter.app/)).
- **Rust toolchain (rustup)** – For future Soroban or Stellar contract development (optional for frontend-only use).
- **Stellar CLI** – For future contract build/deploy (optional for frontend-only use).

## Installing Rust (rustup)

Rust is required if you plan to build or deploy Soroban smart contracts later. The same repository may include contract code; rustup provides the toolchain and targets (e.g. `wasm32v1-none`) needed for that.

Install the Rust toolchain using the official installer:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

On Windows, download and run [rustup-init](https://rustup.rs/) from the official site. After installation, restart your terminal and verify:

```bash
rustc --version
```

## Installing Stellar CLI

The Stellar CLI is used to build and deploy Soroban smart contracts and to interact with Stellar networks (e.g. Testnet) from the command line. It is not required for frontend-only usage (wallet connect and message signing) but is useful for contract development and deployment.

- **macOS / Linux:**

  ```bash
  curl -fsSL https://github.com/stellar/stellar-cli/raw/main/install.sh | sh
  ```

- **Windows:** Use the [Stellar CLI releases](https://github.com/stellar/stellar-cli/releases) installer or a package manager such as `winget`.

After installation, restart your terminal and verify:

```bash
stellar --version
```

For this project, only **Testnet** is used; ensure any keys or deploy commands use `--network testnet`.

## Project Setup

1. **Clone the repository**

   ```bash
   git clone https://github.com/ilkaycanguder/stellar-freighter-dapp.git
   cd stellar-freighter-dapp
   ```

2. **Install dependencies**

   From the project root, install the frontend dependencies:

   ```bash
   cd frontend
   npm install
   ```

3. **Run the development server**

   ```bash
   npm run dev
   ```

4. **Open the project in the browser**

   Navigate to [http://localhost:3000](http://localhost:3000). You should see the Stellar Pulse UI and a way to connect the wallet and sign a message.

## Wallet Setup

To use the app with Freighter:

1. **Install Freighter Wallet** – Add the [Freighter](https://www.freighter.app/) extension to your browser.
2. **Create or import a wallet** – Set up a new wallet or import an existing one (Testnet only for this demo).
3. **Switch to Stellar Testnet** – In Freighter, select **Testnet** as the network so all operations use test funds.
4. **Connect the wallet to the app** – In the app, click the connect (or equivalent) action and approve the connection in Freighter. Your shortened address should appear when connected.

## Current Limitations

- **No backend** – The application does not use a server or database; all logic is in the browser and wallet.
- **No Soroban smart contracts yet** – There are no on-chain contract invocations in this frontend-only scope; only wallet connection and message signing.
- **Frontend and wallet only** – Interaction is limited to the Next.js app and the Freighter extension on Stellar Testnet.

## Future Improvements

- **Soroban smart contract integration** – Add a contract (e.g. to record a "pulse" or state) and invoke it from the frontend.
- **On-chain state updates** – Persist user actions or attestations on Stellar via contract calls.
- **Backend API** – Optional server for indexing, analytics, or non-custodial features.
- **Production deployment** – Deploy the frontend (e.g. Vercel) and, when applicable, use mainnet with proper security and compliance.

## Disclaimer

- This project is for **Stellar Testnet only**. No mainnet or real funds are involved.
- No real value is held or transferred; test assets only.
- The project is for **educational and demonstration purposes** (e.g. bootcamp or technical evaluation). Use at your own risk and do not rely on it for production use without further security and compliance review.
