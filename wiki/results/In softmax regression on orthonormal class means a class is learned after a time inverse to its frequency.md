---
type: result
summary: "Without noise in the inputs, gradient flow on the cross-entropy of a linear softmax classifier learns each class at a time equal to about the logarithm of the number of classes divided by the frequency of the class."
rigor: proved
kind: lemma
provenance: published
source: "[[tsiolis2026sgd]]"
locator: "Lemma 2.1, Appendix A.1"
assumes: ["[[Classes of one shared input vector with a linear softmax model]]", "[[Linear softmax classifier without bias]]", "[[Weight matrix of the linear softmax model starts at zero]]", "[[Gradient flow on the population cross-entropy]]", "[[Cross-entropy loss]]"]
independent-of: [regime]
about: ["[[Learning order from the data distribution]]", "[[Late discovery of a weak feature]]", "[[Neural scaling laws]]"]
review: draft
---

Let all inputs of class $i$ be the same vector $e_i$, and let the class frequencies $\omega_1, \dots, \omega_q$ be any positive numbers that add up to one ([[Classes of one shared input vector with a linear softmax model]]). The source allows any orthonormal vectors in place of the standard basis vectors $e_i$, which is the same problem in rotated coordinates. Train a [[Linear softmax classifier without bias]] from zero by gradient flow on the population cross-entropy. Let $\rho_i(t)$ be the probability that the model gives to the correct label on $e_i$, which starts at $1/q$. Then each $\rho_i$ follows an equation of its own,

$$\frac{\mathrm{d}\rho_i}{\mathrm{d}t} = \frac{q}{q-1}\, \omega_i\, \rho_i (1 - \rho_i)^2,$$

and for a fixed level $c$ with $1/q < c < 1$ it first reaches $c$ at the time

$$T_i = \frac{q-1}{q}\, \frac{1}{\omega_i} \left[ \log\frac{c}{1-c} + \frac{1}{1-c} + \log(q-1) - \frac{q}{q-1} \right] \asymp \frac{\log q}{\omega_i}.$$

The formula is exact for all training time. The order in which the classes are learned is the order of their frequencies.

```quote
Given the target (1.1), suppose that $\sigma^{2}=0$. Fix $c\in(1/K,1)$ and define the hitting time $t_{i}(c):=\inf\{t:p_{i|i}(t)\geq c\}$ under population gradient flow (2.1) with the cross-entropy loss. [...] Lemma 2.1 holds for any choice of $\pi_{1},\dots,\pi_{K}$, not just power law.
```

```figure
id: softmax-class-learning-times
title: Probability of the correct label against training time *t* for classes of different frequency
about: The exact solution of the lemma for q classes with frequencies proportional to i^(−α). With u = 1/(1 − ρ) the learning-time formula of the statement, solved for the probability ρ at the time t, reads u + ln(u − 1) = q/(q − 1) · (1 + ω t) − ln(q − 1). The figure finds u at each time for the classes 1, 10 and 50, for t from 1 to 100,000. On the logarithmic axis the curves are copies of each other, moved by the ratio of the frequencies.
x: training time *t* | 1 .. 100000 | log
y: probability of the correct label | 0 .. 1
control: a | exponent of the class frequencies *α* | 0.5 .. 2.5 step 0.1 | 1.5
control: q | number of classes *q* | 50, 100, 200, 400 | 100
let: z = sum(i, 1, q, i^(-a))
let: r = q / (q - 1)
series: the most frequent class | 1 - 1/root(u, r, r*(1 + x/z) + 1, u + ln(u - 1 + 1e-12) - r*(1 + x/z) + ln(q - 1))
series: class 10 | 1 - 1/root(u, r, r*(1 + x*10^(-a)/z) + 1, u + ln(u - 1 + 1e-12) - r*(1 + x*10^(-a)/z) + ln(q - 1))
series: class 50 | 1 - 1/root(u, r, r*(1 + x*50^(-a)/z) + 1, u + ln(u - 1 + 1e-12) - r*(1 + x*50^(-a)/z) + ln(q - 1))
```

> [!notation]
> - $q$ — the number of classes.
> - $\rho_i$ — the probability that the model gives to class $i$ on the input of that class; the source writes it `p_{i|i}`.
> - $T_i$ — the time at which class $i$ is learned; the source writes it `t_i(c)`.
> - $c$ — the level of probability at which a class counts as learned.

## Proof

In the source, Appendix A.1. From zero, the scores of any input add up to zero at all times, and without noise the scores of the wrong classes on $e_i$ are all equal. This leaves one variable for each class. Its equation is separable, and integrating it from $1/q$ to $c$ gives the formula.

## Remarks

- The classes do not interact: the equation of a class contains its own frequency, the number of classes and no other class. Learning a frequent class neither helps nor delays a rare one.
- On real features the source finds a similar order with a different power. It trains the last layer on frozen ResNet-18 features of ImageNet, subsampled to power-law class frequencies, and fits learning times that grow as the power 1.16 to 1.18 of $(\log q)/\omega_i$ (Appendix F).
- [[Under heavy-tailed class imbalance gradient descent is slow on the low-frequency classes while sign descent is not]] treats the same model. It gives the late decay of the loss of each class, and shows that sign descent removes the dependence on the frequency.
