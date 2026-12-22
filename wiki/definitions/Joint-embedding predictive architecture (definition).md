---
type: definition
kind: object
summary: An encoder for one modality trained on positive pairs to bring their embeddings together while an anti-collapse term acts on the distribution of embeddings.
axis: architecture
source: "[[balestriero2026proving]]"
locator: "Section 2.1, Equation (1)"
review: draft
---

A **joint-embedding predictive architecture** (JEPA) is an architecture for one modality whose encoder $\psi$ maps an observation to an embedding in $\mathbb{R}^{\kappa}$ and is trained on positive pairs of observations by minimizing a prediction term between the two embeddings plus an anti-collapse term that depends on $\psi$ only through the distribution of its embeddings. In the analysis of [[balestriero2026proving]] the predictor is the identity, so the prediction term compares the two embeddings directly, and both terms are invariant to a common rotation of the embedding space.

```quote
Let a world be a finite set of states $z\in\mathcal{Z}$ with probabilities $p(z)>0$, and let $M\geq 2$ modalities observe it, modality $m$ through an injective rendering $x=g_{m}(z)$, e.g., the pixels of a photograph or the tokens of a caption. A JEPA of modality $m$ is trained on positive pairs $(g_{m}(z),g_{m}(z^{\prime}))$ whose world states are drawn from a symmetric positive-pair distribution $(z,z^{\prime})\sim\pi_{m}$ with both marginals equal to $p$. [...] a prediction term $\ell$ plus an anti-collapse term $\Omega$ that depends on $f$ only through the distribution of its embeddings (possibly a hard constraint, $\Omega\in\{0,\infty\}$).
```

> [!notation]
> - $\psi$ — the encoder of the JEPA: the map from observations of one modality to embeddings.
> - $\kappa$ — the embedding dimension of a JEPA.

## Remarks

- The source's experiments use the identity predictor; it notes that JEPAs used as world models predict one embedding from the other through a learned predictor, often conditioned on an action, and that this analysis does not cover that case ([[balestriero2026proving]], Section 2.1).
- The source writes the embedding dimension as `k`; this note writes it $\kappa$ and keeps the source's symbol in the quotation.
- Other sources use the name for methods without an anti-collapse term. In [[arbel2026peira]] a linear predictor joins the two embeddings and collapse is to be avoided by a stopped gradient, as in [[Self-distillation flow with an optimal linear predictor]]. In an idealized model this does not suffice: see [[Collapse is a stable equilibrium of self-distillation with an optimal linear predictor]].
