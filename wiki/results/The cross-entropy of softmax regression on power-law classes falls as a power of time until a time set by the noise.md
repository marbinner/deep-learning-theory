---
type: result
summary: "For class frequencies that fall with an exponent above one, gradient flow lowers the cross-entropy of a linear softmax classifier as a power of time between a plateau and a tail in one over time, up to a time inverse to the noise."
rigor: proved
kind: theorem
provenance: published
source: "[[tsiolis2026sgd]]"
locator: "Theorem 2.6 and Proposition 2.3, Appendix A"
assumes: ["[[Class mixture with orthonormal means and power-law class frequencies]]", "[[Linear softmax classifier without bias]]", "[[Weight matrix of the linear softmax model starts at zero]]", "[[Gradient flow on the population cross-entropy]]", "[[Cross-entropy loss]]", "[[Training time of softmax regression at most a constant over the noise of the classes]]"]
uses: ["[[In softmax regression on orthonormal class means a class is learned after a time inverse to its frequency]]"]
shows: ["[[Neural scaling laws]]"]
explains: ["[[Neural scaling laws]]"]
quantity: ["[[Population risk]]"]
about: ["[[Neural scaling laws]]", "[[Predicting scaling exponents from data]]", "[[Learning order from the data distribution]]"]
review: draft
---

Take a [[Class mixture with orthonormal means and power-law class frequencies]]: $q$ classes with frequencies $\omega_i = i^{-\alpha}/Z$ and sub-Gaussian noise of parameter $0 < \sigma \le 1$ around each class mean. Train a [[Linear softmax classifier without bias]] from zero by gradient flow on the population cross-entropy. There are constants $c_\star > 0$ and $0 < c_1 < c_2$ such that, **for all times $t \le T = c_\star/\sigma$** and for $\alpha > 1$, the risk satisfies

$$R(t) \asymp \begin{cases} \log q & t \lesssim Z \log q, \\ (\log q)^{2 - 1/\alpha}\; t^{-(1 - 1/\alpha)} & Z \log q \lesssim t \le c_1 Z q^\alpha \log q, \\ q/t & t \ge c_2 Z q^\alpha \log q. \end{cases}$$

The exponent $1 - 1/\alpha$ of the middle phase is set by the class frequencies. For $\alpha \le 1$ the three phases remain, but the middle one is not a power law. Between the last two phases lies a window, in which the last classes are learned, that the source does not describe. Without noise, $\sigma = 0$, the same law holds with no limit on the time (Proposition 2.3).

```quote
Given the target (1.1) with $\alpha>0$ and $0<\sigma^{2}\leq 1$, there exists a time horizon $T=c_{*}/\sigma$ for some $c_{*}>0$ and constants $0<c_{1}<c_{2}$ such that the cross-entropy risk along population gradient flow (2.1) satisfies, for $t\leq T$, [...] If $\sigma\gtrsim 1/(Z_{K,\alpha}\log K)$, the risk dynamics are not guaranteed to exit the early phase.
```

```figure
id: softmax-power-law-classes-loss
title: Cross-entropy against training time *t* for classes with power-law frequencies
about: The case without noise. The loss is the sum over the q classes of ω_i · (−ln ρ_i(t)), where the probability ρ_i of the correct label is the exact solution of Lemma 2.1 of the source, found at each time from its learning-time formula. The grey line is the law of the middle phase, (log q)^(2 − 1/α) · t^(−(1 − 1/α)), drawn with the constant one; the theorem gives the law up to a constant. Drawn for t from 1 to 100,000, with at most 100 classes.
x: training time *t* | 1 .. 100000 | log
y: cross-entropy *R* | 0.001 .. 10 | log
control: a | exponent of the class frequencies *α* | 1.2 .. 3 step 0.1 | 2
control: q | number of classes *q* | 10, 30, 100 | 100
let: z = sum(i, 1, q, i^(-a))
let: r = q / (q - 1)
series: loss without noise | sum(i, 1, q, -i^(-a)/z * ln(1 - 1/root(u, r, r*(1 + x*i^(-a)/z) + 1, u + ln(u - 1 + 1e-12) - r*(1 + x*i^(-a)/z) + ln(q - 1))))
series: law of the middle phase | ln(q)^(2 - 1/a) * x^(-(1 - 1/a)) | grey
```

> [!notation]
> - $q$ — the number of classes.
> - $\alpha$ — the exponent with which the class frequencies fall.
> - $\omega_i$ — the frequency of class $i$.
> - $T$ — the last time that the theorem covers.
> - $c_\star$ — a constant of the theorem that does not depend on the noise.
> - $c_1$ — a constant of the theorem; it and $c_2$ mark the end of the middle phase and the start of the last one.

## Proof

In the source, Appendix A. Without noise each class follows an equation of its own ([[In softmax regression on orthonormal class means a class is learned after a time inverse to its frequency]]), and the risk is the sum over the classes. At time $t$ the classes with $\omega_i \gtrsim (\log q)/t$ have been learned, and the others still cost $\omega_i \log q$ each. With $\omega_i \asymp i^{-\alpha}$ and $\alpha > 1$, the first unlearned class has rank of order $(t/\log q)^{1/\alpha}$, and the sum over the unlearned classes gives the middle phase. With noise, the proof treats the noise terms as a perturbation, which it controls as long as the weights are small compared with $1/\sigma$. The weights grow at most linearly in time, and this gives the limit $T$.

## Remarks

- **How far the theorem reaches depends on the noise.** For $\sigma \gtrsim 1/(Z \log q)$ it does not show that the loss leaves the plateau. For smaller noise the middle phase is reached, but only the first $(\sigma Z \log q)^{-1/\alpha}$ classes are shown to be learned. The last phase is reached for $\sigma \lesssim 1/(Z q^\alpha \log q)$. The theorem does not say what happens after $T$.
- **No staircase.** The loss follows the power law as soon as it leaves the plateau. The source contrasts this with sums of single-index functions under the squared loss, whose loss falls in visible steps at first (Remark 2.4).
- The model is linear in its inputs, and no feature is learned in the sense of a hidden layer. What is learned one after the other is the classes.
- With the squared loss after the softmax, the classes are also learned one after the other, but more slowly: without noise, class $i$ needs a time of order $q/\omega_i$ in place of $(\log q)/\omega_i$, and the last phase falls as $t^{-1/2}$ (Remark 2.5, Appendix E.2).
- [[One-pass SGD follows the power-law cross-entropy curve of gradient flow at a small learning rate]] is the version for SGD.
