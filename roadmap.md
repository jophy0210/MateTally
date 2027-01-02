# MateTally Roadmap

## Core

- Account: email + password, access and refresh tokens, device sessions, admin rights, last seen time
- OAuth2 and OIDC login (external IdP, e.g. Pocket ID)
- Person: name, nickname, notes
- Work history: company, job title, dates; many per person
- Contact methods: many phones, emails, addresses, URLs, social and chat handles
- Relationships: custom types (each with its opposite), links both ways
- Groups: custom colour, members
- Important dates: birthday, anniversary, custom; repeat; remind some days before
- Photos: upload, show, cache
- Search: fuzzy search on name, phone, notes
- API: REST with OpenAPI, API tokens

## Contact shortcuts

- Call: tap a phone number to open the Android dialler
- WhatsApp: open a chat with a phone number (wa.me)
- Instagram: open a profile link
- Other social media

## Debts

- One debt book per person
- Direction: I lent (they owe me) or I borrowed (I owe them)
- Amount and currency (default USD, can change)
- Dates: lent date, due date (optional)
- Reason: note
- Repayments: many, partial (date, amount); the rest is calculated
- Status: open or paid off
- Per person: net amount; all people: total lent, total borrowed, net
- Reminder: due or unpaid (optional)

## Petty ledger

- One timeline per person
- Event: date, text, type (favour +, grudge -, other), score, tags
- Example tags: dinner treat, helped me, late, borrowed and not returned, bad words
- Stats: per person (favour score, grudge score), number of events
- All people: ranking or overview (optional)
- Filter: by person, tag, date
- Private: only the owner can see it

## Diary

- Timeline linked to several people

## Custom fields

- Custom fields: text, number, yes/no, choice

## Data

- Trash: soft delete and restore
- Find and merge duplicates
- Import and export (vCard, JSON)

## Calendar and graph

- Calendar
- Relationship graph

## Sync, offline and conflicts

- The phone keeps a local copy of the data.
- Delta sync: changes made offline are sent when the phone is online again.
- Conflict policy (choose one): server wins, client wins, or ask the user.
- Example: edit a contact offline, then the server has a newer version.
  The policy decides what happens.

## Notifications

- Email reminders for dates and debts

## Integrations

- Immich (photos, birthdays)

## Settings

- Languages: English and Chinese (Traditional and Simplified)
- Dark and light theme

## Tables

- account
- person
- contact_method
- important_date
- relationship_type
- relationship
- person_group
- person_group_member
- job
- debt
- repayment
- ledger_event
- tag
- ledger_event_tag
- diary_entry
- diary_entry_person
- custom_field
- custom_field_option
- custom_field_value
- device_session
- api_token
