## ADDED Requirements

### Requirement: A JS function whose body is JSX ends at its last tag
The audit SHALL end an arrow function whose unparenthesised body is JSX at its closing or self-closing tag, so a helper takes no assertion from the statements after it.

#### Scenario: AUDIT-083 A JSX helper without a semicolon takes no later assertion
- **WHEN** a test file has `const ui = () => <p>x</p>`, `() => <>x</>` or `() => <App />` without a semicolon, then a test holding `expect(1).toBe(1)`, then `it('A-1 renders', () => { render(ui()) })`
- **THEN** `sj audit` reports `assertion-free-test` for `A-1 renders`
