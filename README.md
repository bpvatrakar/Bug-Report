# Bug Report

## Project Description
The Bug Report contract enables users to submit and track bug reports on the Stellar blockchain. It allows creating bug reports with unique IDs and descriptions that can be retrieved for review. This provides a transparent way to track bugs that cannot be altered once reported. The contract uses minimal storage to keep costs low.

This contract is perfect for software development teams, QA departments, or organizations that need to maintain transparent bug tracking systems. By storing bug reports on the blockchain, you create a permanent record that cannot be deleted or altered, ensuring that all reported bugs are preserved. The contract is ideal for software bug tracking, quality assurance, issue reporting, or any scenario where you want to maintain a permanent, verifiable record of reported bugs.

**Key Benefits:**
- **Permanent Records**: Bug reports are stored permanently and cannot be deleted
- **Transparency**: All bug reports are publicly verifiable on the blockchain
- **Accountability**: Development teams can demonstrate they track all reported bugs
- **No Censorship**: Bug reports cannot be removed or altered
- **Cost-Effective**: Low storage costs for maintaining bug tracking systems
- **Global Access**: Bug reports can be submitted from anywhere

![Contract Explorer](img/contract-explorer.png)

**Contract Address:** `CDQX3TVQXKK3UHA2IGUBREZMNGFJJZ5XYBGJHD4BW5OQMOT32MVRRJNH`

**View on Stellar Expert:** [https://stellar.expert/explorer/testnet/contract/CDQX3TVQXKK3UHA2IGUBREZMNGFJJZ5XYBGJHD4BW5OQMOT32MVRRJNH](https://stellar.expert/explorer/testnet/contract/CDQX3TVQXKK3UHA2IGUBREZMNGFJJZ5XYBGJHD4BW5OQMOT32MVRRJNH)

## Features
- Simple getter function to retrieve bug reports
- Simple setter function to report bugs
- Basic storage model using bug ID to description mapping
- Minimal, gas-efficient logic

## Building the Contract

To build use:
```bash
stellar contract build
```

## Deploy to Testnet
Run:

```bash
stellar contract deploy \
  --wasm target/wasm32v1-none/release/project-46.wasm \
  --source-account alice \
  --network testnet \
  --alias project-46
```


