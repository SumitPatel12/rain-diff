# Vouchers at checkout

## Plain language {#checkout-outcome}

Customers can now add a voucher at checkout. The account total includes the voucher immediately. Entering zero or a negative amount leaves the total unchanged.

## Core logic

The checkout API checks that the amount is positive. It then saves the voucher before recalculating the total, so the next balance includes the new amount without a separate refresh.

## How it works

### Validate the amount {#validate-amount}

`server/src/Api/VouchersController.cs:23` checks the requested amount before calling the payment service.

### Recalculate the total after saving {#save-payment}

`server/src/Services/VoucherService.cs:27-31` saves the new voucher. `server/src/Services/AccountService.cs:44-58` includes committed vouchers in the total.

## Invariants

- A voucher amount is positive. {#inv.amount}
  Enforced: `server/src/Api/VouchersController.cs:23`

## Not changed

A payment with no voucher follows the existing checkout flow.

## Verify by hand

- Pay an account with a valid voucher and confirm the total includes it after reload.
- Submit a voucher of zero and confirm that checkout rejects it without changing the total.
