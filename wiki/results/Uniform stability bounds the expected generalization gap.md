---
type: result
summary: A uniformly stable learning algorithm has expected generalization gap at most its stability parameter, whatever the data distribution, the loss and the model.
rigor: proved
kind: theorem
provenance: published
source: "[[hardt2016train]]"
locator: "Theorem 2.2"
assumes: ["[[Uniform stability]]", "[[Training set drawn independently from the data distribution]]"]
independent-of: [target, architecture, initialization, objective, regime]
quantity: ["[[Generalization gap (definition)]]"]
review: draft
---

Let $A$ be a [[Uniform stability|uniformly stable]] learning algorithm with parameter $\varepsilon_{\mathrm{stab}}$, and let the training sample $S$ be drawn i.i.d. from the distribution $\mathcal{D}$. Then the expected [[Generalization gap (definition)|generalization gap]] of the predictor $f(\cdot; A(S))$ that $A$ returns satisfies

$$\left| \mathbb{E}_{S,A}\Bigl[ \hat R\bigl(A(S)\bigr) - R\bigl(A(S)\bigr) \Bigr] \right| \le \varepsilon_{\mathrm{stab}} ,$$

where $R(A(S))$ is the risk of the predictor and $\hat R(A(S))$ its empirical risk on $S$, and the expectation is over the sample and the randomness of $A$. Nothing is assumed about the distribution, the loss, the model or the number of examples beyond the draw of the sample: the theorem is a statement about algorithms.

```quote
Theorem 2.2 .
[Generalization in expectation]

Let $A$ be $\epsilon$-uniformly stable. Then,

$$\left|\operatorname{\mathbb{E}}_{S,A}\left[R_{S}[A(S)]-R[A(S)]\right]\right|\leq\epsilon\,.$$
```

## Proof

In the source, in the proof of Theorem 2.2: it writes the expected empirical risk of the algorithm's output as the expected loss on a fresh example drawn from a second sample, independent of the first, and compares the loss of the output trained on the first sample at that example with the loss of the output trained on the first sample with its $i$-th example replaced. By symmetry the empirical risk of the modified sample at that example has the same expectation, so the difference between the expected empirical risk and the expected risk is a sum of $n$ terms, each bounded by $\varepsilon_{\mathrm{stab}}/n$ by uniform stability. The source attributes the argument to Lemma 7 of Bousquet and Elisseeff.

## Remarks

- The bound is in expectation over the sample and over the randomness of the algorithm. A bound that holds with high probability needs more than stability of order $1/\sqrt{n}$: [[hardt2016train]] say in their Section 7 that the standard techniques of Bousquet and Elisseeff need a stability parameter of order $1/n$ for an exponential concentration inequality, and leave the high-probability case for stochastic gradient descent open.
- The theorem bounds the gap by the stability parameter and says nothing about how small that parameter is for a particular algorithm; that is the content of the stability results for [[Stochastic gradient descent (definition)|stochastic gradient descent]] of [[hardt2016train]].
- The gap is written here as the empirical risk minus the risk, as in the source, which bounds its absolute value; the definition of the [[Generalization gap (definition)|generalization gap]] writes the risk minus the empirical risk, so the two differ by a sign inside the absolute value.