---
type: result
summary: "In softmax regression on power-law classes, SGD with one fresh example for each step has the same three-phase loss curve as gradient flow, with high probability, up to a time inverse to the noise and for a small enough learning rate."
rigor: proved
kind: theorem
provenance: published
source: "[[tsiolis2026sgd]]"
locator: "Theorem 4.1, Appendix C"
assumes: ["[[Class mixture with orthonormal means and power-law class frequencies]]", "[[Linear softmax classifier without bias]]", "[[Weight matrix of the linear softmax model starts at zero]]", "[[One-pass SGD]]", "[[Learning rate small enough for SGD to track the population cross-entropy flow]]", "[[Cross-entropy loss]]", "[[Training time of softmax regression at most a constant over the noise of the classes]]"]
uses: ["[[The cross-entropy of softmax regression on power-law classes falls as a power of time until a time set by the noise]]"]
shows: ["[[Neural scaling laws]]"]
quantity: ["[[Population risk]]"]
about: ["[[Neural scaling laws]]", "[[Predicting scaling exponents from data]]"]
review: draft
---

Take the data and the model of [[The cross-entropy of softmax regression on power-law classes falls as a power of time until a time set by the noise]], and train by SGD with one fresh example for each step ([[One-pass SGD]]) and the learning rate $\eta$. Fix a failure probability $\delta$ and a horizon $T \le c_\star/\sigma$. If $\eta$ is small enough ([[Learning rate small enough for SGD to track the population cross-entropy flow]]), then with probability at least $1 - \delta$ the risk after $n$ steps satisfies, for every $n \le T/\eta$ and with $t = \eta n$,

$$R \asymp \begin{cases} \log q & t \lesssim Z \log q, \\ (\log q)^{2 - 1/\alpha}\; t^{-(1 - 1/\alpha)} & Z \log q \lesssim t \le c_1 Z q^\alpha \log q, \\ q/t & c_2 Z q^\alpha \log q \le t \le T, \end{cases}$$

for frequencies that fall with an exponent $\alpha > 1$. Each step uses one new example, so $n$ is at once the number of steps and the number of examples. At a fixed learning rate the loss falls with the number of examples with the exponent $1 - 1/\alpha$.

```quote
In the same setting as Theorem 2.6, consider online SGD (Algorithm 1) with learning rate $\eta>0$. Fix $\delta\in(0,1)$ and a finite horizon $T\leq T_{\sigma}:=c_{*}/\sigma$. For each iteration $n$, define the effective optimization time $t_{n}=\eta n$.
```

> [!notation]
> - $q$ — the number of classes.
> - $\alpha$ — the exponent with which the class frequencies fall.
> - $c$ — the small constant in the bound on the learning rate.
> - $T$ — the horizon that the theorem covers.
> - $\delta$ — the failure probability.
> - $c_\star$ — the constant of the horizon; it and the constants $c_1 < c_2$ do not depend on the noise.
> - $c_1$ — the constant that marks the end of the middle phase; $c_2$ marks the start of the last one.

## Proof

In the source, Appendix C, in two steps. The risk is convex and smooth in the weights, so gradient descent on the population risk stays close to gradient flow. The fluctuations of SGD around it form a martingale, whose size is controlled through $\mathbb{E}\lVert x \rVert^2 \le 1 + \sigma^2 d$. This is where the dimension enters the condition on the learning rate.

## Remarks

- The learning rate has to be small in terms of the risk at the end of the horizon, so a longer horizon needs a smaller learning rate and more examples for the same effective time.
- The theorem is about fresh examples. The source leaves passes over the same data open (Section 5).
- For $\alpha \le 1$ the same three phases hold with a middle phase that is not a power law.
