---
type: definition
kind: object
aliases: [Masked sparse coding objective]
summary: "A sparse coding loss that decodes a code from the unmasked coordinates of the measurement and evaluates squared reconstruction error only on the masked coordinates."
axis: objective
source: "[[chidambaram2023hiding]]"
locator: "Section 3, Eqs. (3.3)-(3.4)"
review: draft
---

Fix a non-empty mask $M \subset [d]$ of coordinates. For a measurement $y$ with visible coordinates $[y]_M$ and masked coordinates $[y]_{[d]\setminus M}$, the **masked sparse coding loss** first decodes a $k$-sparse code from the visible coordinates by orthogonal matching pursuit on the masked dictionary $P_M B$,

$$\hat{z}([y]_M) = g_{\mathrm{OMP}}([y]_M, P_M B, k),$$

and then evaluates the squared reconstruction error only on the masked complement:

$$L_{\mathrm{mask}}(B,k,M) = \mathbb{E}_y\left[ \left\lVert [y]_{[d]\setminus M} - [B\hat{z}]_{[d]\setminus M} \right\rVert^2 \right].$$

```quote
We can formalize this as the following masking objective:

$\displaystyle L_{mask}(B,k,M)$
$\displaystyle=\mathbb{E}_{y}\left[\norm{[y]_{[d] \setminus M} - [B\hat{z}]_{[d] \setminus M}}^{2}\right]$

(3.3)

$\displaystyle\text{where }\hat{z}([y]_{M})$
$\displaystyle=g_{\textnormal{OMP}}([y]_{M},P_{M}B,k)$

(3.4)
```

> [!notation]
> - $\hat{z}$ — the decoded $k$-sparse coefficient vector.
> - $M$ — the non-empty subset of coordinates $[d]$ used as the unmasked (visible) part for decoding; its complement $[d]\setminus M$ is the masked part on which reconstruction error is scored.
> - $P_M$ — the restriction operator that selects the coordinates in $M$; $P_M B$ is the dictionary restricted to those coordinates.
> - $g_{\mathrm{OMP}}$ — the orthogonal matching pursuit decoder returning a $k$-sparse code.
> - $L_{\mathrm{mask}}$ — the masked sparse coding loss.

## Remarks

- The decoding step uses the visible coordinates and the reconstruction error is evaluated only on the masked coordinates, so a dictionary that fits the noise in the visible coordinates gains nothing on the independent noise in the masked coordinates.
- The source notes that any least-squares-based decoder with a support-recovery guarantee could replace orthogonal matching pursuit (Section 3 of [[chidambaram2023hiding]]).
