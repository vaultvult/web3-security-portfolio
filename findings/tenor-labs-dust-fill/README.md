# Tenor Labs - Dust Fill Attack Causes Collateral Rounding to Zero, Leading to Arbitrary Liquidation

## Severity: High

## Summary
The `CollateralTransferLib.transferCollaterals` function uses `mulDivDown` to calculate the pro-rata collateral to transfer from the source market to the target market during a migration. If a borrower has accrued interest, their `sourceDebtBefore` will be slightly larger than their collateral amount. An attacker can exploit this by performing a "dust fill" (e.g., repaying 1 wei), causing the pro-rata collateral calculation to round down to `0`. 

Because the target market records a new debt without receiving any collateral, the target position's Loan-to-Value (LTV) ratio is instantly inflated. An attacker can then liquidate the borrower's *pre-existing* collateral on the target market in the next block, resulting in a permanent loss of funds for the borrower.

## Vulnerability Details
In `src/libraries/CollateralTransferLib.sol`, the `transferCollaterals` function calculates the collateral to transfer using the following logic:

```solidity
if (sourceDebtBefore != repaidUnits) {
    collateralToTransfer = collateralToTransfer.mulDivDown(repaidUnits, sourceDebtBefore);
}
