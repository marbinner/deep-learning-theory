---
type: result
summary: For a two-layer ReLU network that fits the source exactly, an invertible input perturbation with unchanged labels can be solved by tuning only the first layer, while tuning only the last layer can fail.
rigor: proved
kind: proposition
provenance: published
source: "[[lee2022surgical]]"
locator: "Section 3.1, Proposition 1; Appendix A.1"
assumes: ["[[Two-layer ReLU network with an unnormalized readout]]", "[[Squared loss]]", "[[Invertible input perturbation with unchanged labels]]", "[[Pretrained two-layer network fits the source distribution exactly]]"]
independent-of: [initialization, algorithm, regime]
models: ["[[Two-layer network]]"]
about: ["[[Layerwise costs of adaptation]]"]
review: draft
---

Take a [[Two-layer ReLU network with an unnormalized readout]] trained on the [[Squared loss|squared loss]] so that its pretrained parameters attain zero source population loss ([[Pretrained two-layer network fits the source distribution exactly]]), and suppose the target data satisfy [[Invertible input perturbation with unchanged labels|an invertible input perturbation with unchanged labels]]. Write the readout as $v$ and the first-layer weight matrix as $W$.

- **First-layer tuning suffices.** For every $A$, $P_{\mathrm{src}}$ and $P_{\mathrm{trg}}$ satisfying the input perturbation, there is a choice of the first-layer weights $W$ with the pretrained readout held fixed such that the target population loss is zero: $\min_{W} L_{\mathrm{trg}}(\hat v_{\mathrm{src}}, W) = 0$.
- **Last-layer tuning need not suffice.** There exist $A$, $P_{\mathrm{src}}$ and $P_{\mathrm{trg}}$ satisfying the input perturbation for which no choice of the readout $v$ with the pretrained first layer $\hat W_{\mathrm{src}}$ held fixed attains zero target loss: $\min_{v} L_{\mathrm{trg}}(v, \hat W_{\mathrm{src}}) > 0$.

> [!notation]
> - $v$ — the readout (second-layer weight vector) of the network.
> - $\hat v_{\mathrm{src}}$, $\hat W_{\mathrm{src}}$ — the pretrained readout and first-layer weight matrix.

```quote
For all $A,P_{\mathrm{src}},P_{\mathrm{trg}}$ with $x_{\mathsf{trg}}=Ax_{\mathsf{src}}$ for invertible $A$ and $y_{\mathsf{trg}}=y_{\mathsf{src}}$, there exists a first-layer $B$ that can minimize the target loss: $\min_{B}L_{\mathsf{trg}}(\hat{v}_{\mathsf{src}},B)=0$.
However, changing the last layer may not be sufficient: there exists such $A,P_{\mathrm{src}},P_{\mathrm{trg}}$ such that the target loss is non-zero for any choice of last layer $v$: for all $i$, $\min_{v}L_{\mathsf{trg}}(v,\hat{B}_{\mathsf{src}})>0$.
```

## Proof

The source proves this in Appendix A.1. For the first part, setting the first-layer weights to $W = \hat W_{\mathrm{src}} A^{-1}$ gives $\varphi(W x_{\mathrm{trg}}) = \varphi(\hat W_{\mathrm{src}} A^{-1} A x_{\mathrm{src}}) = \varphi(\hat W_{\mathrm{src}} x_{\mathrm{src}})$ because $\varphi$ is applied entrywise and $A^{-1} A = I$, so the pretrained readout reproduces $y_{\mathrm{trg}} = y_{\mathrm{src}}$ and the target loss is zero: the pre-activation is the same and ReLU is applied entrywise, so the hidden layer is the same. For the second part, the source takes $A = -I$ and a source distribution whose pretrained first-layer pre-activations have all entries positive on the source support; then the target pre-activations are all non-positive, the ReLU output is zero, and every readout gives positive target loss against labels not identically zero.

## Remarks

- The result is an existence statement about the parameter values that solve the target objective. It does not say that gradient descent reaches the first-layer solution or that last-layer tuning always fails; the failure is shown only for the constructed distribution.
- The source writes the first-layer matrix as `B` and the width as `k`; this note writes the matrix as $W$ and uses the wiki's width $m$, because the wiki uses $B$ for the batch size.
- The source notes that the invertible perturbations include brightness shifts and Gaussian blur as special cases, while pixelation is a non-invertible linear projection and lies outside this proposition.
- This proposition explains why an input-level shift can favor early layers; the opposite case of a label scaling is [[Last-layer tuning can fit a scaled label that first-layer tuning cannot]].
