---
type: result
summary: In a three-parameter model of an induction head trained by gradient flow from zero, the readout forms after a time of order N and the matching and previous-token steps after times of order N^2, with N the number of pairs in the context.
rigor: proved
kind: theorem
provenance: published
source: "[[musat2025emergence]]"
locator: "Theorem 2 and Corollary 1, proof in Appendix B"
assumes: ["[[In-context lookup of item-label pairs with isotropic embeddings]]", "[[Orthonormal pairs with the query on the last pair]]", "[[Only the three parameters of the induction head are trained]]", "[[Squared loss]]", "[[Zero initialization]]", "[[Gradient flow (definition)]]"]
shows: "[[Induction heads]]"
quantity: "[[Formation time of a three-parameter induction head]]"
architectures: ["[[Transformers]]"]
about: ["[[Birth of an induction head]]", "[[Training dynamics of attention]]", "[[Specialization of attention heads]]"]
review: draft
---

Consider [[In-context lookup of item-label pairs with isotropic embeddings|in-context lookup]] with $N$ pairs, where the inputs are [[Orthonormal pairs with the query on the last pair|orthonormal and the query repeats the last item]]. Train [[Only the three parameters of the induction head are trained|only the three parameters]] of the induction head: the previous-token step $\alpha$, the matching step $\beta$ and the readout $\gamma$. Use [[Gradient flow (definition)|gradient flow]] with unit rate on the [[Squared loss]], from $\alpha=\beta=\gamma=0$. Let $\tau_\alpha$, $\tau_\beta$ and $\tau_\gamma$ be the times at which each first reaches $1/2$. For every large enough $N$,

$$\tau_\gamma<\tau_\beta<\tau_\alpha,\qquad \tau_\gamma\asymp N,\qquad \tau_\beta\asymp N^2,\qquad \tau_\alpha\asymp N^2 .$$

So the time at which all three have reached $1/2$, the [[Formation time of a three-parameter induction head|formation time]] of the head, is of order $N^2$.

```quote
In this case, for large enough $N$, parameters always emerge in the order $T_{\gamma}<T_{\beta}<T_{\alpha}$ and the emergence times asymptotically follow:
```

> [!notation]
> - $N$ — the number of item-label pairs in the context.
> - $\tau_\alpha$ — the time at which $\alpha$ first reaches $1/2$; $\tau_\beta$ and $\tau_\gamma$ are those of $\beta$ and $\gamma$.

## Proof

Appendix B. The loss is an explicit function of the three numbers. With $\alpha$ and $\beta$ near zero the second layer attends almost evenly to about $2N$ positions, so the pull on $\gamma$ is of order $1/N$. Once $\gamma$ is of order one, the pull on $\beta$ is of order $1/N^2$: one factor $1/N$ because the query gives the right label little weight, and one because the label has picked up its item with weight of order $1/N$ only. The pull on $\alpha$ is about $\beta$ times that on $\beta$, so it follows later.

## Remarks

- **Training time.** The theorem gives the order of the time and not the constant. The clock is that of gradient flow on the loss of one task, with unit rate, in a model where every other weight is held at zero.
- The order in which the parts form is readout, then matching, then previous-token step. In a standard two-layer attention-only transformer trained with AdamW and the cross-entropy, the source sees the same order (Section 4).
- The source checks the scaling in simulations of the three-parameter model with SGD on batches of 64 sequences. For the two attention steps they use a threshold of 0.1 in place of $1/2$ (Figure 6, Appendix F).
- Isotropy of the data is not needed here. With orthonormal inputs and the answer in the last pair, every distribution of the inputs gives the same loss (Appendix B).
- **What does not follow.** The query always repeats the last pair, so the distance of the repeat does not enter. Every sequence contains the answer, so neither does the frequency of repeats. The source leaves a translation to natural text open. It suggests as a hypothesis that items which come in clusters may speed up the head, by shortening the effective length of the context.
- In language models the measured dependence on the context length has the opposite sign when time is counted in updates: [[The update at which induction heads emerge follows a power law in batch size and context length]]. The two statements do not contradict each other. There a longer context brings more tokens and more repeats per update; here it only adds pairs that do not help.
