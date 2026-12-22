---
type: result
summary: When the output map already answers common tokens from memory, the population gradient along the induction-head direction shrinks to the share of the data that memory cannot answer, in the limit of a large vocabulary and a saturated memory.
rigor: proved
kind: theorem
provenance: published
source: "[[musat2026invariant]]"
locator: "Theorem 2, proof in Appendix D.4"
assumes: ["[[Block-list prediction with interchangeable tokens]]", "[[Attention-only transformer with merged key-query matrices and fixed value maps]]", "[[Cross-entropy of the next token]]", "[[Large vocabulary with a saturated memorized association]]"]
independent-of: [initialization, algorithm]
uses: ["[[Invariant manifold of inductive reasoning]]"]
architectures: ["[[Transformers]]"]
about: ["[[In-context versus in-weights learning]]", "[[Induction heads]]", "[[Birth of an induction head]]"]
review: draft
---

Take a two-layer [[Attention-only transformer with merged key-query matrices and fixed value maps|attention-only transformer]] with one head per layer on in-context pairs. A query token is rare with probability $\rho$. A common query has, with probability $\nu$, a partner in the context that differs from the one it usually has. Let $\theta$ be weights with an induction head only, and let $\theta_{\mathrm{mem}}$ add the output map that answers a common token with its usual partner, with scale $\delta$. Write $\nabla_{\mathrm{ind}}\mathcal L$ for the derivative of the loss along the direction of the induction head. Under [[Large vocabulary with a saturated memorized association]],

$$\mathbb E\left[\nabla_{\mathrm{ind}}\mathcal L(\theta+\theta_{\mathrm{mem}})\right]=\bigl(\rho+(1-\rho)\nu\bigr)\,\mathbb E\left[\nabla_{\mathrm{ind}}\mathcal L(\theta)\right]+O\!\left(N_{\mathrm v}\,\mathrm{e}^{-\delta}+\frac1{N_{\mathrm v}}\right),$$

where $N_{\mathrm v}$ is the size of the vocabulary. The factor is the share of the data that memory gets wrong.

```quote
In the presence of an IWL circuit with logit scale $\delta$, the ICL circuit receives a population gradient suppressed by a data-dependent factor:
```

> [!notation]
> - $\rho$ — the probability that a query token is rare.
> - $\nu$ — the probability that a common query has another partner in the context than its usual one.
> - $\theta_{\mathrm{mem}}$ — the weights that answer a common token with its usual partner.
> - $\delta$ — the scale of the logits that the memorized association gives.
> - $\nabla_{\mathrm{ind}}$ — the derivative along the unit direction, in the space of the weights, that strengthens all three parts of the induction head together.
> - $N_{\mathrm v}$ — the number of tokens in the vocabulary.

## Proof

Appendix D.4. The data are split into three parts. Where memory answers correctly, the loss and its gradient are of order $N_{\mathrm v}\mathrm{e}^{-\delta}$. Where the query is rare, memory is silent and the gradient is unchanged. Where the partner differs from the usual one, memory votes for a wrong token, which changes the gradient by order $1/N_{\mathrm v}$. The gradient without memory is the same on the three parts, by the symmetry of the tokens.

## Remarks

- **A statement about a gradient, not about a time.** The theorem compares the gradient at two points of weight space. The source concludes from it that the induction head forms later when fewer tokens are rare. It proves no bound on the delay, and the one training setting that it describes has a single share of rare tokens (Appendix D.1).
- In the source's simulations the memorized association grows first and saturates before the three parts of the induction head have moved much (Section 4.2).
- The last condition of the theorem says that the usual partner of the query never appears among the other pairs of the context. Without it the error has a further term of the order of the number of pairs over the number of common tokens (Remark 1).
