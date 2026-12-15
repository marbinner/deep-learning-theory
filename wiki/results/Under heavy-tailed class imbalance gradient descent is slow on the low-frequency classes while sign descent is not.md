---
type: result
summary: On a simplified imbalanced problem in continuous time, gradient flow decreases the loss of a class at a rate proportional to the inverse of its frequency times time, while sign descent is immune to the frequency.
rigor: proved
kind: theorem
provenance: published
source: "[[kunstner2024heavytailed]]"
locator: "Theorem 3"
about: ["[[Adaptive gradient methods]]"]
uses: ["[[Sign descent (definition)]]", "[[Gradient flow (definition)]]"]
assumes: ["[[Classes of one shared input vector with a linear softmax model]]"]
independent-of: [target, architecture, initialization]
shows: ["[[Implicit bias]]"]
review: draft
---

[[kunstner2024heavytailed]] prove that heavy-tailed class imbalance separates gradient flow from [[Sign descent (definition)|sign descent]]. The problem has $q$ classes with frequencies $\omega_1, \ldots, \omega_q$, all samples of a class are the same vector, the $k$-th standard basis vector $e_k$, and the model is a linear softmax map trained on the cross-entropy loss. In continuous time, initialized at zero, the loss of class $k$,

$$\operatorname{loss}_k(t) = -\log\bigl(\operatorname{softmax}(W(t) e_k)_k\bigr),$$

decreases at the rate

$$\operatorname{loss}_k(t) = \Theta\bigl(1/(\omega_k t)\bigr) \quad \text{under gradient flow}, \qquad \operatorname{loss}_k(t) = \Theta\bigl(\exp(-c\,t)\bigr) \quad \text{under sign descent},$$

where $c$ is a constant of the problem and $\omega_k$ the frequency of class $k$: the rate of gradient flow carries the frequency of the class in the denominator, so a class of frequency $\omega_k$ is learned $\omega_{\max}/\omega_k$ times slower than the fastest class, while the rate of sign descent does not mention the frequency at all. The source reads this as the formal version of the mechanism behind its experiments: gradient descent scales the progress on each class by its frequency, while the sign of the update is blind to it.

```quote
This setting is trivial as a possible solution is ${\mathbf{W}}=\alpha{\mathbf{I}}$ with $\alpha\to\infty$, or taking one step of gradient descent with an arbitrarily large step-size. [...] In this simplified setting, we show that the continuous time variant of gradient descent, gradient flow, and sign descent as a proxy for Adam, obtain qualitatively different convergence rates (proof in Appendix I). [...] On the simple imbalanced setting, gradient flow and continuous time sign descent initialized at ${\mathbf{W}}=0$ minimize the loss of class $k$, $\ell_{k}(t)=-\log(\sigma({\mathbf{W}}(t){\mathbf{e}}_{k})_{k})$, at the rate $\displaystyle\text{Gradient flow: }\quad\ell_{k}(t)=\Theta\mathopen{}\mathclose{{\left({1}/{\pi_{k}t}}}\right),$ $\displaystyle\text{Continuous time sign descent: }\quad\ell_{k}(t)=\Theta\mathopen{}\mathclose{{\left(e^{-ct}}}\right).$ The difference between the sublinear rate of gradient flow ($1/t$) and linear rate of sign descent ($e^{-t}$) is similar to existing results for overparameterized logistic regression, where normalized updates converge faster as they keep increasing the margin despite small gradients (Nacson et al., 2019). The novel element is that the convergence of gradient flow strongly depends on the class frequencies $\pi$, while the convergence of sign descent is independent of the class frequencies.
```

> [!notation]
> - $c$ — the constant of the exponent of the sign-descent rate; the source writes it `$c$`, and its Lemma 7 shows the dynamics of the lemma give $2t$ in place of $c\,t$ (see the second remark).
> - $e_k$ — the $k$-th standard basis vector; the source writes it `${\mathbf{e}}_{k}$`.
> - $\omega_k$ — the frequency of class $k$ in the training sample; the source writes it `$\pi_{k}$`, a letter this wiki gives to the ratio of the circumference of a circle to its diameter.
> - $\operatorname{softmax}$ — the map that turns a vector of scores into probabilities; the source writes it `$\sigma$`.
> - $\operatorname{loss}_k$ — the loss of class $k$; the source writes it `$\ell_{k}$`.

## Proof

The source proves the theorem in Appendix I, by following the dynamics of the diagonal weights of the linear model in continuous time: under gradient flow the weight of class $k$ moves at a speed proportional to $\omega_k$, while under sign descent it moves at a speed that does not depend on $\omega_k$.

## Remarks

- The setting is stripped down: every sample of a class is the same basis vector, the problem is solvable in one large step, and the source calls it oversimplified and biased towards sign descent because the inputs are aligned with the basis vectors.
- The rate of sign descent above is the one the source's Theorem 3 states. Its proof, Lemma 7 of Appendix I, finds that under continuous-time sign descent the weight of class $k$ on its own basis vector grows as $t$ and each other weight on that vector falls as $-t$. It then writes the loss as $\log\bigl(1 + (c-1)\exp(-c\,t)\bigr)$. With those weights the scores are $t$ for the correct class and $-t$ for the others, so the loss of class $k$ is $\log\bigl(1 + (c-1)\,\mathrm{e}^{-2t}\bigr)$: the exponent that the lemma's own dynamics give is $2t$, not $c\,t$. Either way the rate is exponential and does not depend on the frequency $\omega_k$, which is what the theorem is about.
- The theorem is about gradient flow and continuous-time sign descent, not about Adam with its momentum and its second-moment average; the source uses sign descent as a proxy for Adam, and its experiments (its Figures 1-5) compare gradient descent, normalized gradient descent, sign descent and Adam on transformers, ResNets, ViTs and linear models under heavy-tailed imbalance.
- The source's experiments show the gap across class frequencies already with full-batch deterministic gradient descent, so it is not caused by the noise of minibatches; among the methods compared, changing the update direction to the sign is what closes the gap.
- The source writes the frequencies `$\pi_{k}$`, the number of classes `c`, the loss `$\ell_{k}$`, the softmax `$\sigma$` and the weight matrix `${\mathbf{W}}$`; this wiki writes the weight matrix as in [[Notation for data and models]], writes the number of classes as $q$, as [[Classes of one shared input vector with a linear softmax model]] does, and declares $c$, $e_k$, $\omega_k$, $\operatorname{softmax}$ and $\operatorname{loss}_k$ here.