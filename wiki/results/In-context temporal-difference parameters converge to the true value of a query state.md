---
type: result
summary: In a finite ergodic Markov reward process with the enumerating prompt, an L-layer sparse looped linear transformer with in-context temporal-difference parameters converges to the true value as L tends to infinity.
rigor: proved
kind: theorem
provenance: published
source: "[[wang2025towards]]"
locator: "Section 4, Theorem 1"
assumes: ["[[Discounted Markov reward process]]", "[[Ergodic transition dynamics]]", "[[Prompts that enumerate all states and expected next features]]", "[[Sparse looped linear transformer]]", "[[Depth of the architecture tends to infinity]]"]
uses: ["[[In-context temporal-difference parameters]]"]
independent-of: [initialization, objective, algorithm]
architectures: ["[[Transformers]]"]
review: draft
---

Consider a [[Discounted Markov reward process]] with finite state space $\mathcal{S}$ whose transition dynamics satisfy [[Ergodic transition dynamics]]. Let the prompt $Z_0$ be constructed as in [[Prompts that enumerate all states and expected next features]], let the transformer be the $L$-layer sparse looped linear transformer of [[Sparse looped linear transformer]], and let its parameters be the [[In-context temporal-difference parameters|in-context temporal-difference parameters]] $\theta_L^{\mathrm{TD}}$. Then for every query state $s_{\mathrm{query}}\in\mathcal{S}$, as the depth $L$ tends to infinity ([[Depth of the architecture tends to infinity]]),

$$\lim_{L\to\infty} \mathrm{TF}_L\bigl(Z_0;\theta_L^{\mathrm{TD}}\bigr) = v(s_{\mathrm{query}}),$$

where $v(s_{\mathrm{query}})$ is the true value of the query state in the Markov reward process.

```quote
#### Theorem 1 .

Given a query state $s_{q}\in\mathcal{S}$ and constructing $Z_{0}$ as (8), it holds that
$\lim_{L\to\infty}\text{TF}_{L}\quantity(Z_0;\theta_L^\td)=v(s_{q})$.
```

## Proof

The source proves the theorem in its Appendix B.1. The linear transformer layers with the in-context temporal-difference parameters implement a batched temporal-difference update whose weights converge to the value function of the Markov reward process as the number of layers grows; the one-hot feature map and the enumerating prompt supply the states, their discounted expected next features and their rewards, so the readout at the query state converges to $v(s_{\mathrm{query}})$.

## Remarks

- The result is for policy evaluation: the policy is fixed and the transformer estimates its value function. It is not a statement about control or about a policy that improves.
- The statement is asymptotic in depth $L$. The source's experiments in Section 6 are finite-depth and finite-context measurements on Boyan's chain, reported separately in the paper note.
- The source requires the prompt to enumerate the whole finite state space, which it notes in Section 7 is hard to realise in continuous-state environments.
- The result is independent of the initialization, the training objective and the algorithm that finds the parameters; those parts are listed under `independent-of`.
