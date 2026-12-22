---
type: result
summary: On the token extraction task all softmax heads first move together towards the mean signal in an effective time of order one, and separate from each other only after a time of order log d, that is after more than order d log d sequences.
rigor: heuristic
provenance: published
source: "[[sagitova2026specialization]]"
locator: "Propositions III.3 and III.4, Appendix A.2.1"
assumes: ["[[Token extraction with hidden sequence-dependent directions]]", "[[Attention heads averaged with equal weight]]", "[[Independent Gaussian attention vectors with norm of order one]]", "[[Squared loss]]", "[[Fresh-batch SGD on attention heads with learning rate over batch size below one over the token dimension]]", "[[Token dimension tends to infinity at a fixed number of tokens and heads]]", "[[Small mean signal and small initial attention vectors]]"]
uses: ["[[Overlaps of attention heads with hidden directions]]", "[[SGD on averaged attention heads follows a closed gradient flow of their overlaps]]"]
shows: "[[Abrupt transitions in training]]"
quantity: "[[Specialization time of attention heads]]"
models: ["[[Teacher-student setup]]"]
architectures: ["[[Transformers]]"]
supports: ["[[Conjecture that the rescaled specialization time of attention heads is deterministic]]"]
about: ["[[Training dynamics of attention]]", "[[Specialization of attention heads]]"]
review: draft
---

In the setting of [[SGD on averaged attention heads follows a closed gradient flow of their overlaps]], let $\bar a=\mathbb E[a]$ be the mean of the weights of the hidden directions, and suppose that $a$ has some variance in a direction orthogonal to $\bar a$. Training then has two phases.

1. **No specialization.** If $\bar a\neq 0$, there is an effective time $\tau_{\mathrm u}\asymp 1$ at which every head has the same overlaps with the hidden directions, $q_h(\tau_{\mathrm u})=c\,\bar a+O(d^{-1/2})$ with one constant $c>0$ of order one. If $\bar a=0$, the overlaps do not move in this phase.
2. **Specialization.** If $\lVert\bar a\rVert$ and the initial norm of the attention vectors are [[Small mean signal and small initial attention vectors|small enough]], independently of $d$, there is a time $\tau_{\mathrm s}\asymp\log d$ at which the overlaps orthogonal to $\bar a$ are of order one for every head, and at which some pair of heads has $\lVert q_h-q_{h'}\rVert_2\asymp 1$.

Since $\eta/B=o(1/d)$, the first phase takes more than order $d$ sequences and the second more than order $d\log d$.

```quote
Assume that $||\mathbb{E}\theta||_{2}$ and $\eta$ are small enough, independently of $D$. There is a time $\tau^{\mathrm{s}}=\Theta(\log D)$ at which, for all $h\in[H]$, $||P_{\bot\mathbb{E}\theta}\,m_{h}(\tau^{\mathrm{s}})||_{2}=\Theta(1)$ and the heads start specializing: $||m_{h}-m_{h^{\prime}}||_{2}=\Theta(1)$ for some $h\neq h^{\prime}$.
```

> [!notation]
> - $a$ — the weights of the hidden directions in one sequence.
> - $\bar a$ — the mean of $a$ over the sequences.
> - $q_h$ — the vector of overlaps of head $h$ with the hidden directions.
> - $h$ — the index of a head.
> - $c$ — a positive constant that is the same for all heads.
> - $\tau$ — effective training time: the learning rate times the number of steps.
> - $\tau_{\mathrm u}$ — the time at which all heads have reached the mean signal together.
> - $\tau_{\mathrm s}$ — the time at which the heads separate.
> - $\zeta$ — an arbitrarily small positive exponent in the bound of Lemma A.5 of the source.

## Derivation

At $q=0$ the gradient of the loss points along $\bar a$ for every head, and the set of identical heads is invariant under the flow, so the heads move together (Lemmas A.6 and A.7). The state they reach is a saddle. Its Hessian has negative eigenvalues in the directions of $a$ that vary, and the most negative ones make the heads differ (Lemma III.1). The distance from the saddle starts at order $d^{-1/2}$ and grows like an exponential of $\tau$, so it reaches order one after a time of order $\log d$.

## Remarks

- **Why this note says heuristic.** The source states both parts as propositions. Its argument for the second is not complete. It assumes that the parts of the heads orthogonal to the hidden directions stay near zero, and that the heads split evenly. The estimate with noise is proved for $\bar a=0$ only, with constant probability and an upper bound $O(d^{1+2\zeta}\log d)$ on the number of sequences for every constant exponent $\zeta>0$ (Lemma A.5); for $\bar a\neq0$ the source writes that it believes the same reasoning applies (Appendix A.2.1).
- In the simulation of the source with $d=10^4$ and two heads, the heads start to learn the mean signal by $\tau\approx1$ and separate at $\tau\approx10$ (Figure 1).
- The source finds the same behaviour in simulations with a mean and an initialization that are not small (Figures 1 to 3, Appendix E.1).
- For two-layer networks the analogous event is the end of the symmetric plateau: [[A soft committee machine learns through a plateau before its units specialise]].
