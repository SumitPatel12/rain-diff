# Vouchers at checkout

## Plain language {#checkout-outcome}

Customers can include an optional voucher when they pay an account. An accepted voucher appears in the displayed account total once the payment succeeds. If the payment fails, the account shows no voucher for that attempt.

## Core logic

`server/src/Api/VouchersController.cs:23` rejects an amount outside the allowed range. `server/src/Services/VoucherService.cs:27-31` saves the voucher and payment in one transaction, so both records survive or neither does. The account query then includes the saved vouchers when it calculates the total.

## Intent

Keeping the voucher and payment together prevents an incomplete checkout from changing a customer's account total.

## How it works

### Validate the amount {#validate-amount}

`server/src/Api/VouchersController.cs:23` checks the requested amount before calling the payment service.

### Save the voucher with the payment {#save-payment}

`server/src/Services/VoucherService.cs:27-31` writes both records in the same transaction. `server/src/Services/AccountService.cs:44-58` includes committed vouchers in the total.

## Invariants

- A voucher amount is positive and no higher than the account total. {#inv.amount}
  Enforced: `server/src/Api/VouchersController.cs:23`

## Not changed

A payment with no voucher follows the existing checkout flow.

## Verify by hand

- Pay an account with a valid voucher and confirm the total includes it after reload.
- Interrupt a payment before it completes and confirm that no voucher appears for that attempt.
