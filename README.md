# CafePoints

## Project Title
CafePoints

## Project Description
CafePoints is a Soroban smart contract for a cafe loyalty points program. The cafe administrator can issue points to customer accounts after purchases. Customers can redeem points from their own accounts, and anyone can check a customer's balance or the cumulative number of points issued.

## Project Vision
CafePoints aims to replace paper loyalty cards with points recorded on Stellar. It helps cafes track customer rewards and lets customers check and redeem their balances using their Stellar addresses.

## Key Features
- **One-time initialization:** The administrator sets the cafe's admin address once and must authorize the call.
- **Point issuance:** Only the configured administrator can add a positive number of points to a customer's account.
- **Point redemption:** A customer must authorize redemption from their own account, and cannot redeem more than their balance.
- **Balance lookup:** Anyone can query a customer's current points.
- **Issued points total:** Anyone can query the cumulative total issued; redemptions do not reduce it.
- **Update timestamp:** Account data records the ledger timestamp of the most recent issuance or redemption.

## Usage Instructions
1. Build and deploy the contract to Stellar testnet using Stellar CLI.
2. Call `init` once with the cafe administrator's address; the administrator must authorize the call.
3. Call `add_points` as the configured administrator, providing the customer's address and a positive point amount.
4. Call `redeem` as the customer, providing their own address and a positive amount no greater than their balance.
5. Call `get_points` with a customer address or `get_total_issued` to view the cumulative issued points.

Example invocations after deployment:

```sh
stellar contract invoke --id <contract-id> --source-account student --network testnet -- init --admin <admin-address>
stellar contract invoke --id <contract-id> --source-account student --network testnet -- add_points --admin <admin-address> --customer <customer-address> --points 10
stellar contract invoke --id <contract-id> --source-account student --network testnet -- redeem --customer <customer-address> --points 5
stellar contract invoke --id <contract-id> --source-account student --network testnet -- get_points --customer <customer-address>
stellar contract invoke --id <contract-id> --source-account student --network testnet -- get_total_issued
```

## Future Scope
- Add configurable reward offers that customers can select when redeeming points.
- Add point expiration policies.
- Add administrator transfer or update functionality.
- Emit events for point issuance and redemption.

## Technology Stack
- Rust and soroban-sdk
- Stellar testnet
- Stellar CLI

## Contract Detail
Contract ID: <C... from stellar contract deploy>
Deployer: <G... from stellar keys address student>
![Contract on Stellar Expert](image.png)
