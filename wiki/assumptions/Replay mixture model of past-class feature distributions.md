---
type: assumption
summary: In the terminal phase, a past-class feature distribution with replay is a mixture of the neural-collapse distribution and the out-of-distribution distribution, with mixing weight that increases with buffer size.
axis: trajectory
source: "[[lanzillotta2026heads]]"
locator: "Section 4.2.3, Hypothesis 2"
review: draft
---

For each past-task class $a$, the feature distribution at time $t$ is modeled as

$$g_t(x)\sim \omega_a\,\mathcal{D}_{\mathrm{NC}}+(1-\omega_a)\,\mathcal{D}_{\mathrm{OOD}},$$

where $\mathcal{D}_{\mathrm{NC}}$ is the neural-collapse distribution obtained when training on the full class data, $\mathcal{D}_{\mathrm{OOD}}$ is the out-of-distribution distribution found without replay (mean in the inactive subspace $A^\perp$), and $\omega_a\in[0,1]$ is a mixing coefficient that is a monotonic function of the buffer size. The model is exact at $\omega_a=0$ and $\omega_a=1$ and interpolates in between; $\omega_a$ is not derived from the buffer size.

```quote
#### Hypothesis 2 .

The class structure in feature space emerges smoothly as a function of the buffer size, with past-task features retaining a progressively larger component in $S$.

To formalize this intuition, we introduce a mixture model for the asymptotic feature distribution under replay.
Let $\pi_{c}\in[0,1]$ denote a monotonic function of the buffer size, representing the fraction of the NC-like component retained in $S$.
Then, in the terminal phase of training, the feature distribution of class $c$ can be expressed as a mixture

$$\phi(x)\sim\pi_{c}\,\mathcal{D}_{\text{NC}}+(1-\pi_{c})\,\mathcal{D}_{\text{OOD}}.$$

This model is exact in the extremes ($\pi_{c}=0$ or $1$) and interpolates for intermediate buffer sizes.
```

> [!notation]
> - $g$ — the feature map; $g_t$ is its value at time $t$.
> - $a$ — a past-task class; the source writes it `c`.
> - $\omega_a$ — the mixing coefficient: the fraction of the neural-collapse component retained in the active subspace; the source writes `\pi_c`.
> - $\mathcal{D}_{\mathrm{NC}}$ — the neural-collapse feature distribution when training on all class data; the source writes it `\mathcal{D}_{\text{NC}}`.
> - $\mathcal{D}_{\mathrm{OOD}}$ — the out-of-distribution feature distribution when there is no replay; the source writes it `\mathcal{D}_{\text{OOD}}`.
> - $A$ — the active subspace spanned by current training class means; the source writes it `S`; its orthogonal complement is $A^\perp$.

## Remarks

- This is Hypothesis 2 of the source, used to derive the replay separability bounds; it is a modelling assumption about the trajectory of old-class features, not a theorem about optimization.
- The source says in one place that the anchoring strength grows superlinearly in single-head models (CIL, DIL) and sublinearly in multi-head TIL (Section 4.2.3, after Corollary 2), and in another that the mixing coefficient $\omega_a$ grows sublinearly in single-head settings and superlinearly in multi-head TIL (Section 4.2.3, Discussion).
