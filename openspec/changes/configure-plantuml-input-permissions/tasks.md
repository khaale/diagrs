## 1. Policy and integration

- [ ] 1.1 Define the runtime options and diagnostics. Gate existing relative includes and literal procedure calls on the direct API and the facade. Document migration and update the M2 consumer to opt in.
- [ ] 1.2 Carry policy and budgets into nested input processing. Expose a policy-aware resource resolver contract for subsequent URL, library and theme support. Preserve denied operations for source inspection.

## 2. Verification

- [ ] 2.1 Exercise defaults, independent opt-ins and caller isolation using a recording resolver. Cover direct, facade and render-from-source paths where available.
- [ ] 2.2 Prove a denied nested operation never invokes its handler, a budget stops expansion and unsupported syntax differs from a denial. Extend the tests as later changes introduce each effect.
