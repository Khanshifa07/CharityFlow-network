# CharityFlow Network

## Project Title

**CharityFlow Network**

## Project Description

CharityFlow Network is a blockchain-based transparent donation tracking system built on the Stellar network using Soroban smart contracts. It ensures complete transparency and accountability by tracking every contribution from donor to cause, guaranteeing that funds reach their intended recipients. The system provides immutable records of all donations and disbursements, building trust between donors and charitable organizations.

## Project Vision

Our vision is to revolutionize charitable giving by eliminating opacity and building trust through blockchain technology. We aim to create a world where donors can confidently contribute to causes knowing exactly where their money goes, and charitable organizations can demonstrate their integrity through transparent, verifiable operations. CharityFlow Network seeks to become the standard platform for trustworthy, accountable charitable giving globally.

## Key Features

### 1. **Transparent Donation Tracking**

- Every donation is recorded on the blockchain with complete details
- Immutable records ensure data integrity and prevent tampering
- Real-time visibility of donation status and disbursement

### 2. **Cause Management**

- Create and manage multiple charitable causes
- Track total funds received and disbursed for each cause
- Activate or deactivate causes as needed

### 3. **Secure Donor Authentication**

- Built-in authentication using Stellar addresses
- Ensures only authorized donors can make contributions
- Protects against fraudulent transactions

### 4. **Disbursement Verification**

- Admin-controlled disbursement process
- Prevents duplicate disbursements
- Updates cause totals automatically upon disbursement

### 5. **Complete Audit Trail**

- Timestamp for every transaction
- Track donation flow from receipt to disbursement
- Query donation and cause details anytime

## Contract Details
- Contract Address: CDW3TIOXYJSQL6I67PC3GWVHBT5XYKSEBZLQANLZITJMNH3YLSBD2PXA
![alt text](image.png)
## Future Scope

### Short-term Enhancements

- **Multi-signature approval**: Require multiple admins to approve large disbursements
- **Donor dashboard**: Web interface for donors to view their contribution history
- **Email notifications**: Alert donors when their contributions are disbursed
- **Recurring donations**: Support for automated periodic contributions

### Medium-term Development

- **Impact reporting**: Allow charities to upload impact reports linked to specific donations
- **Milestone-based disbursement**: Release funds when charities achieve predefined milestones
- **Donor badges and rewards**: Gamification to encourage regular giving
- **Integration with fiat payment gateways**: Accept credit cards and bank transfers

### Long-term Vision

- **Cross-chain compatibility**: Enable donations from multiple blockchain networks
- **AI-powered fraud detection**: Automatically flag suspicious activities
- **Global charity marketplace**: Connect donors with verified causes worldwide
- **Smart contract escrow**: Hold funds until charities meet specific conditions
- **DAO governance**: Allow token holders to vote on platform decisions
- **Tax receipt automation**: Generate compliant tax documents for donors
- **Impact measurement metrics**: Track and display real-world outcomes of donations

---

## Smart Contract Functions

### `create_cause(name: String) -> u64`

Creates a new charitable cause and returns its unique ID.

### `make_donation(donor: Address, cause_id: u64, amount: i128) -> u64`

Records a donation to a specific cause. Requires donor authentication.

### `disburse_donation(donation_id: u64)`

Marks a donation as disbursed and updates cause totals. Admin function.

### `view_donation(donation_id: u64) -> Donation`

Retrieves details of a specific donation.

### `view_cause(cause_id: u64) -> Cause`

Retrieves details of a specific charitable cause.

---

## Getting Started

### Prerequisites

- Rust and Cargo installed
- Soroban CLI installed
- Stellar account for testing

### Build the Contract

```bash
cargo build --target wasm32-unknown-unknown --release
```

### Deploy to Stellar Testnet

```bash
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/charityflow.wasm \
  --source <YOUR_SECRET_KEY> \
  --rpc-url https://soroban-testnet.stellar.org \
  --network-passphrase "Test SDF Network ; September 2015"
```

### Invoke Functions

```bash
# Create a cause
soroban contract invoke \
  --id <CONTRACT_ID> \
  --source <YOUR_SECRET_KEY> \
  --rpc-url https://soroban-testnet.stellar.org \
  --network-passphrase "Test SDF Network ; September 2015" \
  -- create_cause \
  --name "Disaster Relief Fund"
```

---

## Contributing

We welcome contributions! Please feel free to submit pull requests or open issues for bugs and feature requests.

## License

MIT License - see LICENSE file for details

## Contact

For questions or support, please open an issue on our GitHub repository.

---

_Built with ❤️ for transparent charitable giving_
