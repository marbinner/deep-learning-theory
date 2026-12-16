---
type: result
summary: For a two-layer ReLU network that fits the source exactly, a scalar rescaling of the labels can be fitted by tuning only the last layer, while tuning only the first layer can fail.
rigor: proved
kind: proposition
provenance: published
source: "[[lee2022surgical]]"
locator: "Section 3.1, Proposition 2; Appendix A.1"
assumes: ["[[Two-layer ReLU network with an unnormalized readout]]", "[[Squared loss]]", "[[Label scaling perturbation with unchanged inputs]]", "[[Pretrained two-layer network fits the source distribution exactly]]"]
independent-of: [initialization, algorithm, regime]
models: ["[[Two-layer network]]"]
about: ["[[Layerwise costs of adaptation]]"]
review: draft
---

Take a [[Two-layer ReLU network with an unnormalized readout]] trained on the [[Squared loss|squared loss]] so that its pretrained parameters attain zero source population loss ([[Pretrained two-layer network fits the source distribution exactly]]), and suppose the target data satisfy [[Label scaling perturbation with unchanged inputs|a label scaling perturbation with unchanged inputs]]. Write the readout as $v$ and the first-layer weight matrix as $W$.

- **Last-layer tuning suffices.** For every $\tau$, $P_{\mathrm{src}}$ and $P_{\mathrm{trg}}$ satisfying the label scaling, there is a choice of the readout $v$ with the pretrained first layer $\hat W_{\mathrm{src}}$ held fixed such that the target population loss is zero: $\min_{v} L_{\mathrm{trg}}(v, \hat W_{\mathrm{src}}) = 0$.
- **First-layer tuning need not suffice.** There exist $\tau$, $P_{\mathrm{src}}$ and $P_{\mathrm{trg}}$ satisfying the label scaling for which no choice of the first-layer weights $W$ with the pretrained readout $\hat v_{\mathrm{src}}$ held fixed attains zero target loss: $\min_{W} L_{\mathrm{trg}}(\hat v_{\mathrm{src}}, W) > 0$.

> [!notation]
> - $v$ — the readout (second-layer weight vector) of the network.
> - $\hat v_{\mathrm{src}}$, $\hat W_{\mathrm{src}}$ — the pretrained readout and first-layer weight matrix.

```quote
For all $t,P_{\mathrm{src}},P_{\mathrm{trg}}$ with $x_{\mathsf{trg}}=x_{\mathsf{src}}$, and $y_{\mathsf{trg}}=ty_{\mathsf{src}}$, there exists a last-layer $v$ that can minimize the target loss: $\min_{v}L_{\mathsf{trg}}(v,\hat{B}_{\mathsf{src}})=0$. However, changing the first layer may not be sufficient—there exists such $t,P_{\mathrm{src}},P_{\mathrm{trg}}$ such that the target loss is non-zero for any choice of first layer $B$: $\min_{B}L_{\mathsf{trg}}(\hat{v}_{\mathsf{src}},B)>0$
```

## Proof

The source proves this in Appendix A.1. For the first part, setting $v = \tau \hat v_{\mathrm{src}}$ gives $v^\top \varphi(\hat W_{\mathrm{src}} x_{\mathrm{trg}}) = \tau \hat v_{\mathrm{src}}^\top \varphi(\hat W_{\mathrm{src}} x_{\mathrm{src}}) = \tau y_{\mathrm{src}} = y_{\mathrm{trg}}$, so the target loss is zero. For the second part, the source takes $\tau = -1$ and a source distribution for which both the pretrained readout entries and the pretrained pre-activations on the source support are positive; for every first-layer choice, its ReLU output has non-negative entries, so pairing it with the fixed positive readout cannot produce the negative target label, and the target loss is positive.

## Remarks

- The displayed statement in the main text of the source has a typo, writing the final minimum as $=0$ where Appendix A.1 proves $>0$; the quote above is from Appendix A.1.
- The result separates label changes from input changes: a change in the label scaling is absorbed by the last linear layer, while a first-layer-only adjustment may be unable to represent it because the ReLU activation destroys information.
- The source's main-text discussion says "may not achieve non-zero target loss" in one sentence; the formal proposition and its proof give the precise statement that the target loss can be non-zero for every first-layer choice.
