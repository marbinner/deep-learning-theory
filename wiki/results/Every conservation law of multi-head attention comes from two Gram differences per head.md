---
type: result
summary: "For multi-head attention, a function of the weights that gradient flow keeps constant for all data is fixed, on connected pieces, by the query-key and the value-output differences of Gram matrices of each head."
rigor: proved
kind: theorem
provenance: published
source: "[[tran2026conservation]]"
locator: "Theorem 4.3; proof in Appendix B.1"
assumes: ["[[Gradient flow (definition)]]", "[[Loss whose output gradients span the output space]]"]
uses: ["[[Multi-head attention]]", "[[Conservation law of an architecture]]"]
architectures: ["[[Transformers]]"]
independent-of: [data, target, initialization, regime]
about: ["[[Balancedness and conservation laws]]"]
review: draft
---

Take a [[multi-head attention]] layer with $h$ heads, projections $P_i^{\mathrm q}, P_i^{\mathrm k}, P_i^{\mathrm v}$ of head $i$, and output projection $P^{\mathrm{out}}$, whose block of rows for head $i$ is $P_i^{\mathrm{out}}$. Under [[gradient flow (definition)|gradient flow]] on a [[Loss whose output gradients span the output space|loss whose gradients in the output span the output space]], the matrices

$$P_i^{\mathrm q\top} P_i^{\mathrm q} - P_i^{\mathrm k\top} P_i^{\mathrm k} , \qquad P_i^{\mathrm v\top} P_i^{\mathrm v} - P_i^{\mathrm{out}} P_i^{\mathrm{out}\top} , \qquad i = 1, \dots, h ,$$

are conserved, and every [[conservation law of an architecture|conservation law]] of the layer is constant on each connected piece of the sets on which all of them are fixed. There are no conservation laws beyond these.

```quote
Consequently, $h$ is constant on each connected component of the level sets determined by the invariants $Q_{i}^{\top}Q_{i}-K_{i}^{\top}K_{i}$ and $V_{i}^{\top}V_{i}-O_{i}^{\top}O_{i}$ for $i\in[n]$.
```

## Proof

Appendix B.1 of the source, by continuing the output of the layer to complex inputs and comparing its poles. The theorem confirms a conjecture of Marcotte, Gribonval and Peyré, as the source says.

## Remarks

- The query and key projections enter the layer only through the product $P_i^{\mathrm q} P_i^{\mathrm k\top}$, and the value and output projections only through $P_i^{\mathrm v} P_i^{\mathrm{out}}$. Each pair is therefore a two-layer linear map, and its conserved matrix is the one of a two-layer linear network.
- Rotary position encoding breaks most of the first family. What stays is one number for each pair of rotated coordinates: the difference of the squared norms of the two matching columns of the query projection and of the key projection (Theorem 4.4 of the source). Position vectors that are added to the input change nothing.
- The theorem is about the layer alone. Normalization layers and stacked layers are outside its proof (Section 5 of the source).
- The source writes attention without the factor $1/\sqrt{d_{\text{key}}}$, which rescales the weights.
