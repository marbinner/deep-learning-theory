---
type: result
summary: If a signal and its opposite both have probability bounded away from zero, no number of averaged softmax heads drives the token extraction loss to zero; an attention that can switch heads off comes arbitrarily close for a strong signal.
rigor: proved
kind: proposition
provenance: published
source: "[[sagitova2026specialization]]"
locator: "Proposition IV.3, proof in Appendix A.3"
assumes: ["[[Token extraction with hidden sequence-dependent directions]]", "[[Attention heads averaged with equal weight]]", "[[Squared loss]]", "[[Token dimension tends to infinity at a fixed number of tokens and heads]]"]
independent-of: [initialization, algorithm]
uses: ["[[Overlaps of attention heads with hidden directions]]"]
quantity: "[[Population risk]]"
models: ["[[Teacher-student setup]]"]
architectures: ["[[Transformers]]"]
about: ["[[Specialization of attention heads]]", "[[Attention mechanism]]"]
review: draft
---

Consider the [[Token extraction with hidden sequence-dependent directions|token extraction task]], and suppose there is a set $A\subset\mathbb R^F$, disjoint from $-A$, such that the weights $a$ of the hidden directions lie in $A$ and in $-A$ each with probability at least some constant $\delta>0$. Then the population loss of $J$ [[Attention heads averaged with equal weight|averaged softmax heads]] is bounded away from zero, whatever the attention vectors are.

If the heads use the softmax-1, which can switch a head off, the loss can reach zero: when $\lVert a\rVert_2>C$ almost surely, there are attention vectors, biases and a scale whose loss tends to zero as $C\to\infty$, taken after $d\to\infty$. Two heads with opposite attention vectors are enough.

```quote
Assume that there is some disjoint $S\subset\mathbb{R}^{F}$ and $\bar{S}=\{-\theta,\theta\in S\}$ such that $P_{\theta}(S)$ and $P_{\theta}(\bar{S})$ are bounded away from zero by some constant. Then the softmax and softmax-v attentions are not well specified, i.e. $\mathcal{E}_{\mathrm{softmax}}(k,0,0)$ and $\mathcal{E}_{\textnormal{softmax-v}}(k,0,0)$ are bounded away from zero for all $k$.
```

> [!notation]
> - $a$ — the weights of the hidden directions in one sequence.
> - $F$ — the number of hidden directions.
> - $A$ — a set of weights that does not meet its mirror image $-A$.
> - $\delta$ — a positive lower bound on the two probabilities.
> - $J$ — the number of heads.
> - $C$ — a lower bound on the norm of $a$: the strength of the signal.

## Proof

Appendix A.3, by contradiction. The average of $J$ attention weights on the relevant token is close to one only if every head gives that token a weight close to one. A head whose score is high on the relevant token for the weights $a$ has a low score on it for $-a$, so it cannot do both. For the softmax-1 the source writes down two opposite heads with biases between the score of the head that is aligned and that of the head that is not, so that the second is switched off.

## Remarks

- For a signal of fixed strength even the best estimator has a positive loss, because the noise can make an irrelevant token look relevant. The first claim therefore says something about the attention only for a strong signal, which is the case where the softmax-1 succeeds.
- **Opposite means opposite.** The proof compares one signal $a$ with its own opposite $-a$. So for a strong signal it needs both of these to be likely, as they are for a centred Gaussian signal. The condition on the set $A$, as the source prints it, is weaker. It also holds for the flipping spike, where one direction is constant and one changes sign, and there a single softmax head can point towards all signals. The source itself finds the softmax and the softmax-1 close in that case at all signal strengths (Figure 4). This reading of the condition is the note's.
- The source makes the same claim for the softmax-v, in which each head has a trained weight that does not depend on the sequence. The printed proof compares a signal with its opposite head by head and then adds the differences as if they all had the same sign (Eq. 127). With opposite heads they do not, so this note states the claim for equal weights only.
- The source adds that one head for each value of $a$ is enough for the Bayes-softmax to reach the Bayes risk, when $a$ takes finitely many values (Proposition IV.2).
- The result is about what the heads can express, not about training. In simulations with trained heads the loss of the softmax levels off as an isotropic signal grows, while the softmax-1 and the Bayes-softmax go on improving (Figure 4). The source concludes that redundant heads cost performance here unless the normalisation suppresses them, and contrasts this with in-context regression, where it calls redundant components asymptotically harmless (Section V).
