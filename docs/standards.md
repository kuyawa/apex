# APEX Standards

**Status:** Working draft — accepted principles; the normative specification and conformance suite are still to be written  
**General record:** [ARCHITECTURE.md](../ARCHITECTURE.md) — ADR-013  
**Related:** [AppBrowser](AppBrowser.md) · [AppView](AppView.md) · [AppLayout](AppLayout.md) · [AppFormat](AppFormat.md) · [AppScript](AppScript.md) · [AppModules](AppModules.md) · [AppPackage](AppPackage.md) · [AppCapabilities](AppCapabilities.md) · [AppInfo](AppInfo.md) · [AppProtocol](AppProtocol.md) · [AppResources](AppResources.md)

## Purpose

APEX is an open standard, not one company's browser. The specification and its conformance suite are the durable contract; AppBrowser is our reference implementation. Any party can build its own AppBrowser — open source or otherwise — as long as it implements the standard and passes the same tests, just as any party can build a browser that renders HTML.

This is what turns APEX from a product into a platform. The web's openness is not just that anyone may write a browser: its contract is public and testable, which is why Blink, Gecko, and WebKit can compete. APEX should have the same structure.

```text
APEX standard — specifications + conformance tests
  ├── our AppBrowser (reference implementation)
  ├── third-party AppBrowser A
  └── third-party AppBrowser B

All resolve the same app:// URLs and run the same APX.
```

The web makes the same separation: the Chrome Web Store is not the web. App identity, formats, and behavior belong to APEX; a storefront is only a place that distributes apps.

## The compatibility promise

- An app written to the APEX standard continues to run across conforming implementations, runtimes, and storefronts.
- App identity belongs to the APX and its `app://` address, not to a storefront.
- Behavior belongs to the APL, APF, and APS specifications plus AppView semantics, not to one runtime implementation.
- Capabilities and trust belong to the APX permission model, not to whoever distributes the app.
- Changing the implementation language, the engine, or the storefront should not require an app update.
- A third-party AppBrowser may target platforms and hardware we have not reached. It does not need our engine, our runtime code, or our permission to implement the standard.

This promise only holds if APEX's semantics are defined by versioned specifications and conformance tests rather than by the quirks of the current Rust implementation. Otherwise those quirks become the hidden contract, and the next rewrite breaks apps.

## What the standard defines

These are the candidate normative surfaces:

- **Package and identity:** APX/APM archive and manifest formats, signing, integrity, versioning, and updates.
- **App formats:** APL, APF, and APS syntax and semantics.
- **AppView behavior:** the control contracts, focus, selection, actions, events, keyboard behavior, accessibility roles, and observable layout and styling results.
- **Capabilities:** what may be requested, what a grant means, how apps and modules are bounded, and how revocation behaves.
- **Resource governance:** mandatory baseline limits and enforcement points for package and manifest size, counts, decompression, transfers, storage, memory, CPU, bandwidth, and background work; resource quotas are not capability permissions.
- **Addressing and delivery:** `app://` resolution, the ordinary-HTTPS baseline, version negotiation, and any future optimized delivery protocol.
- **Runtime compatibility:** contract versions, how a runtime declares what it supports, and how older packages keep running.

## What stays implementation freedom

- rendering engine, GPU technology, and internal data structures
- implementation language and runtime architecture
- window chrome, Navigator UI, and storefront experience
- developer tools, debuggers, and performance techniques
- platform-specific host integration

Independent implementations must be free to choose these. The conformance suite tests the contract, not the source code.

## Conformance

1. **A public specification from day one.** Write it as if someone else will implement it, even while we are the only implementer.
2. **A public conformance suite.** Independent runtimes must be able to prove compatibility without asking permission. Think of a web-platform-tests equivalent for APEX.
3. **Versioned compatibility promises.** Existing APX packages keep running on future conforming runtimes. The runtime declares which contract versions it supports.
4. **A fair compatibility mark.** "APEX-compatible" can be tested against the suite. The name is protected, but the right to implement is not gatekept.
5. **No required implementation.** Conformance must not require our Rust engine, our AppBrowser code, or a license from us.

### The rendering question

Behavior-level compatibility is clear. Pixel-level determinism is not yet decided: the standard can specify control behavior and layout results while allowing different paint implementations, but if APEX promises a uniform look everywhere, parts of the built-in control set may need more exact visual conformance. Which layer is normative — layout and interaction, or every painted pixel — has to be stated explicitly.

## Security and trust

A standard can define what a capability grant means; each runtime must implement the sandbox and permission broker honestly. Conformance tests can catch violations, but they cannot certify that an implementation is free of vulnerabilities.

Compatibility and trust should therefore be separate signals. A user choosing a third-party AppBrowser should be able to see whether it is APEX-compatible and what security posture it claims. Audits, responsible disclosure, and security updates are matters for the implementation and its maintainers, not things a passing conformance test proves.

## Governance

An open standard needs an open change process. One company must not be able to change the contract at will once independent implementations and app authors depend on it. The eventual shape could be a foundation or another neutral standards body, with public specifications, versioning rules, and a public issue and review process. That structure does not need to be chosen on day one, but the specifications should be written so it can exist.

## What we do now

- Treat APX, APL, APF, APS, AppView semantics, capabilities, and `app://` as specifications to publish, not just as code we happen to run.
- Write conformance tests alongside each feature, against the specification rather than the current implementation.
- Keep the reference implementation separated from the normative text: our code demonstrates the standard, but does not define it.
- Never let a storefront's policy or one host's limitations become a rule of the standard.
- Welcome independent implementations and make the test suite useful to them early.
- Invite input from implementers; the standard improves by being implemented more than once.

## Open questions

- What form does the normative specification take, and what is the public change process?
- How much visual determinism is required beyond behavior and layout semantics?
- Who owns and maintains the conformance suite, its licensing, and its release cycle?
- What are the rules and legal terms for the "APEX-compatible" mark?
- When and how does governance move to a neutral body?
- What separate trust and security signals accompany compatibility?
- How are compatibility versions defined and supported across runtimes?
- Is the reference AppBrowser open source? This is not yet decided; the standard being open does not require it, though open source would make independent verification easier.
