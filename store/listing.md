# Dovetally – Microsoft Store listing (en-US)

## Product name
Dovetally

## Short description
Bookkeeping, a till and stock for small businesses, with an AI agent that does the busy work. Free to start, works offline.

## Description
Dovetally runs the money side of a small business in one app: your books, your till, your stock and your customers, with Dovetally Agent to do the busy work for you.

SELL
• A till that works offline: ring up sales, take cash or card, give change, park a basket and send receipts.
• Orders, unpaid sales and recurring sales in one list.
• Products with prices, costs and stock that updates with every sale, plus low-stock alerts.
• Customers with what they bought and what they owe.

KEEP YOUR BOOKS
• Income and expenses, sorted into categories.
• Snap or upload a receipt: Dovetally reads it and files it for you.
• Invoices, quotes and bills.
• Profit and loss, sales reports and a tax summary, ready when you need them.

DOVETALLY AGENT
• Ask in plain words: "How did sales go this month?", "What did I spend on supplies?", "Make me a profit and loss for this year."
• It reads your books, builds the report and shows you exactly what it used.
• Any change it proposes waits for your approval.

YOUR DATA, YOUR WAY
• Use it without an account: your books stay on this PC.
• Create a free account to back up to your own Google Drive.
• Pro and Plus add cloud sync across devices, teammates and cashiers, and the full AI agent.
• Light and dark themes. English, French, Spanish and Portuguese.

In-app purchases: Dovetally is free to use. Optional Pro and Plus subscriptions are available inside the app.

## Features (one per line, max 20)
Till that works offline, with change, discounts and parked baskets
Products, stock levels and low-stock alerts
Orders, unpaid sales and recurring sales
Customers with purchase history and balances
Income and expenses with categories
Receipt scanning: snap a receipt and it's read and filed
Invoices, quotes and bills
Profit and loss, sales reports and tax summary
Dovetally Agent: ask questions about your business in plain words
Agent changes always wait for your approval
Works without an account; data stays on your device
Free Google Drive backups with an account
Cloud sync, teammates and cashiers on Pro and Plus
Light and dark themes
English, French, Spanish and Portuguese

## Search terms (max 7)
bookkeeping
point of sale
small business accounting
inventory
invoicing
receipt scanner
AI accounting assistant

## Category
Business (subcategory: Accounting & finance if offered; otherwise Productivity as secondary)

## URLs
Privacy policy: https://dovetally.com/privacy/
Website: https://dovetally.com
Support: https://dovetally.com/help/  (support contact: support@dovetally.com)
Terms (if asked for additional license terms): https://dovetally.com/terms/

## Pricing and availability
Base price: Free. Markets: all. Visibility: Public.

## Age rating questionnaire (answers)
Category: Business / productivity app.
Violence, sex, drugs, gambling, profanity: none.
Users can interact / share content: No (no chat between users, no public posts).
Shares user location: No.
Allows digital purchases: Yes (in-app subscriptions).
Unrestricted internet access: No (only Dovetally's own service and the user's Google sign-in/Drive).
Expected result: IARC 3+ / Everyone.

## Notes for certification (reviewer only)
Dovetally is a bookkeeping, point-of-sale and inventory app for small businesses, built with Tauri 2 (native Rust shell using WebView2). It loads the Dovetally app from https://dovetally.com/app/ and keeps the user's books on the device (IndexedDB), so it works offline after first launch.

How to test without an account:
1. Launch Dovetally and choose "Continue without an account" (or "Skip setup").
2. Everything works locally: add products under Products, sell from Quick sale, add income/expenses, open Reports.
3. Quickest tour: add 2–3 products, make a sale from Quick sale, then open Reports. Dovetally Agent needs a signed-in account (it runs on our server); the rest of the app does not.

Sign-in (optional): "I have an account" > Continue with Google opens the default browser; after signing in, the browser returns to the app via the dovetally:// link. Email + password sign-in works inside the app.

In-app purchases: optional Pro/Plus subscriptions are sold through our own payment provider (Freemius) for this non-game app, as allowed by App Developer Agreement section 5(d)–(e).

The app requests no special capabilities beyond internet access (runFullTrust is required by the Tauri desktop shell).
