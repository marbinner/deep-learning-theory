---
type: assumption
summary: "Power units start on a common direction in the training subspace. Independent random gaps determine how close each initial weight is to the upper endpoint of its distribution."
axis: [architecture, initialization]
uses: ["[[Two-layer network (definition)]]"]
models: ["[[Two-layer network]]"]
provenance: original
author: "OpenAI GPT-6 (Codex)"
date: "2026-12-14"
about: ["[[Two-layer network]]", "[[Neuron alignment and condensation]]", "[[Randomness of learned features at finite width]]"]
review: draft
---

Take orthogonal unit vectors $u,v$ and an integer $h\geq2$. Use the bias-free [[Two-layer network (definition)|two-layer network]]

$$f(x)=\frac1m\sum_{j=1}^m a_j(w_j^\top x)^h.$$

Draw independent gaps $D_j$ from a common continuous distribution on $(0,1]$ with $\mathbb{P}(D_j\leq z)\sim C z^\kappa$ as $z$ decreases to zero, where $C,\kappa>0$. Start at

$$a_j(0)=(2+D_j)^{-1/(h-1)},\qquad
w_j(0)=\sqrt h\,a_j(0)u+v.$$

Train both layers. Neither the direction constraint nor the relation between the two layers is imposed on subsequent updates.

> [!notation]
> - $u$ — common unit direction in the span of the training inputs.
> - $v$ — unit probe direction orthogonal to that span.
> - $h$ — integer power of the activation.
> - $D_j$ — gap above the lower endpoint of the inverse power of the initial output weight.
> - $z$ — argument of the gap distribution function.
> - $C$ — leading coefficient of the probability of a small gap.
> - $\kappa$ — exponent governing the frequency of small gaps.

## Remarks

The largest output weight has the smallest gap. For the same scale of gaps, a larger exponent leaves fewer units close to the upper endpoint. This assumption fixes the initial directions, so differences between the units come only from their magnitudes.
