---
type: assumption
summary: One finite world is observed by at least two modalities through injective renderings, and all modalities draw positive pairs from one shared symmetric distribution on world states.
axis: data
source: "[[balestriero2026proving]]"
locator: "Section 2.1 and Section 1, Contribution 1"
review: draft
---

There is one finite world $\mathcal{Z}$ of states, with a probability distribution $\rho$ on it such that $\rho(z)>0$ for every state $z$. Each of $M \ge 2$ modalities $a$ observes the world through an injective rendering $g_a : \mathcal{Z} \to \mathcal{S}_a$. All modalities draw their positive pairs $(z,z')$ of world states from one shared symmetric distribution on $\mathcal{Z} \times \mathcal{Z}$ whose two marginals are $\rho$, and modality $a$ sees the pair $(g_a(z), g_a(z'))$.

```quote
In an idealized model, any number of JEPAs trained separately on renderings of one world learn the same embedding up to one rotation each when their positive pairs relate the same world states and their minimizers are unique up to rotation, as we prove for whitened JEPAs under a spectral gap (Sections 2.1 and 2.1); otherwise, their misalignment is bounded by the mismatch of their positive pairs (Section 2.2). [...] Let a world be a finite set of states $z\in\mathcal{Z}$ with probabilities $p(z)>0$, and let $M\geq 2$ modalities observe it, modality $m$ through an injective rendering $x=g_{m}(z)$, e.g., the pixels of a photograph or the tokens of a caption.
```

> [!notation]
> - $\mathcal{Z}$ — the finite set of states of the world.
> - $z$ — a state of the world; $z'$ is a second state paired with it.
> - $\rho$ — the probability distribution on world states, positive at every state.
> - $M$ — the number of modalities observing the world.
> - $a$ — an index over modalities.
> - $g_a$ — the injective rendering of modality $a$: the map from world states to observations of that modality.
> - $\mathcal{S}_a$ — the observation space of modality $a$.

## Remarks

- Injective means that each world state has at most one observation in a modality; the source uses this to identify the training objective on observations with an objective on world states ([[balestriero2026proving]], Section 2.1 and Appendix A.2).
- Sharing positive pairs means that the distributions on world states are the same for every modality; the source calls such positives good views, as opposed to corruptions of a single observation ([[balestriero2026proving]], Sections 2.1 and 2.3).
- The source solves the population problem, so the finite world's distribution is the one the objective averages over; no finite-sample estimation error enters the theorem.
