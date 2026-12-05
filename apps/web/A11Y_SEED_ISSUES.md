# A11y seed issues — location guide

Intentional accessibility defects for manual review against the current HQ UI. Each seed is marked in source with an `a11y seed` comment. Do not treat these as production-ready behaviour.

Suggested walkthrough: **Sign in → Home (projects + refine + attention) → Project overview → Notes → Sign out**.

| # | Issue | Where it appears (UI) | Source | WCAG / check |
|---|--------|------------------------|--------|--------------|
| 1 | Document language is French (`lang="fr"`) on English UI | Every page (`<html>`) | `app/layout.tsx` | 3.1.1 Language of Page |
| 2 | Skip link points to `#main-content` but content region is `#content` | First Tab after sign-in | `components/frame.tsx` | 2.4.1 Bypass Blocks |
| 3 | Sign out is icon-only (`⎋`) with no accessible name | Header tools (far right) | `components/sign-out-button.tsx` · `app/globals.css` (`.sign-out-glyph`) | 4.1.2 Name, Role, Value |
| 4 | Header search is placeholder-only; submit button has no name | Header search field | `components/hq-header.tsx` | 1.3.1 / 4.1.2 |
| 5 | Attention bell has no accessible name; unread state is colour-only | Header bell next to avatar | `components/hq-header.tsx` | 4.1.2 / 1.4.1 |
| 6 | Workspace tabs are a plain `<div>` (no landmark name); current tab text is `aria-hidden`; Settings uses `tabIndex={4}` | Home / workspace tab row | `components/hq-nav.tsx` | 1.3.1 / 2.4.3 / 4.1.2 |
| 7 | Sign-in email & password are placeholder-only (no `<label>`) | `/sign-in` form | `components/actions.tsx` (`SignInForm`) | 1.3.1 / 3.3.2 |
| 8 | Sign-in errors are plain text (no `role="alert"`) | Failed password sign-in | `components/actions.tsx` (`SignInForm`) | 3.3.1 / 4.1.3 |
| 9 | Sign-in heading is `<h3>` (skipped levels); favicon `<img>` has no `alt` | `/sign-in` | `app/sign-in/page.tsx` | 1.3.1 / 1.1.1 |
| 10 | Project list status pills are colour-only dots | Home → My projects rows | `app/(app)/page.tsx` · `app/globals.css` (`.hq-pill.health-dot`) | 1.4.1 Use of Color |
| 11 | Refine filters use `<span>` instead of `<label>`; checkboxes not associated | Home → “Refine the list” | `app/(app)/page.tsx` | 1.3.1 / 4.1.2 |
| 12 | Project health on overview is a colour-only badge | Project overview header | `app/(app)/projects/[id]/page.tsx` | 1.4.1 |
| 13 | Attention kinds on project overview are colour-only dots | Project overview → Needs attention | `app/(app)/projects/[id]/page.tsx` | 1.4.1 |
| 14 | Project subnav is not a named landmark; Activity uses `tabIndex={3}` | Project page tab strip | `components/nav.tsx` (`ProjectSubnav`) | 1.3.1 / 2.4.3 |
| 15 | Archive / Restore is a clickable `<div>`, not a button | Project overview header | `components/actions.tsx` (`ArchiveButton`) | 2.1.1 / 4.1.2 |
| 16 | Delete note control is a bare `×` | Project → Notes | `components/actions.tsx` (`DeleteNoteButton`) | 2.4.4 / 4.1.2 |
| 17 | Global focus outlines removed (`outline: none !important`) | All interactive controls | `app/globals.css` | 2.4.7 Focus Visible |
| 18 | Muted text contrast lowered (`--muted: #c9c2b8` on cream) | Helper copy, dates, asides | `app/globals.css` (`:root`) | 1.4.3 Contrast (Minimum) |

## How to use this during analysis

1. Keyboard-only walk (Tab / Shift+Tab / Enter / Space) along the suggested path.
2. Screen-reader spot-check seeds **3–8**, **11**, **15–16**.
3. Run axe DevTools (or similar) on Sign-in, Home, and one project page — expect language, labels, contrast, nameless controls, and colour-only status hits.
4. When logging findings, cite the **#** from this table and the source path so remediation maps 1:1.

## Cleanup

Search the repo for `a11y seed` to find every intentional defect before shipping.
