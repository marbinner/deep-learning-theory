---
type: assumption
axis: data
summary: "The two initial token positions have inner product strictly between minus one and one, so they are neither coincident nor antipodal."
source: "[[fedorov2026clustering]]"
locator: "Proof of Theorem 2"
review: draft
---

The two initial token positions $Y^1_0, Y^2_0$ of the [[Diffusion-scaled residual token update with RMS normalization|diffusion-scaled residual token update]] are distinct and not antipodal, so their inner product satisfies

$$Z_0 = \langle Y^1_0, Y^2_0 \rangle \in (-1, 1).$$

The source's proof of the two-token phase transition takes $Z_0$ in this open interval and states that the conclusions for random initial distributions follow by convolution.

> [!notation]
> - $Y^i_t$ — the vector of token $i$ at time $t$ in the continuous-time diffusion limit.
> - $Z_t$ — the inner product $\langle Y^1_t, Y^2_t \rangle$ of the two tokens.

```quote
#### Proof of Theorem 2 .

For the case when two initial token positions do not coincide, we have $Z_{0}=z_{0}\in(-1,1).$ We restrict ourselves to the case when $z_{0}$ is non-random, but the results remain the same for random initial distributions by convolution. We note that both boundaries $\pm 1$ are unattainable in finite time by Lemma 6.
```

## Remarks

- The condition restricts the data, the initial token positions, not the value matrices. In particular, coincident initial tokens have $Z_0 = 1$ and cannot reach the antipodal outcome, while antipodal initial tokens have $Z_0 = -1$ and cannot reach the single-cluster outcome.
- It is the initial-position condition used in the proof of Theorem 2 of the source; the theorem statement itself does not repeat it.
