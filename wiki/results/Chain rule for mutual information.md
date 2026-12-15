---
type: result
summary: The information a pair of random variables carries about a third is the information the second carries plus the information the first carries given the second.
rigor: proved
kind: theorem
provenance: published
source: "[[chodrow2017divergence]]"
locator: "Theorem 9"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
quantity: ["[[Mutual information]]"]
uses: ["[[Conditional mutual information]]"]
about: ["[[Information theory basics]]"]
review: source-checked
checked-by: "Qwen/Qwen4-35B-A3B"
---

Let $U$, $V$ and $T$ be random variables with values in finite sets, and let $(V,T)$ be the pair. Then

$$\mathrm{I}(U;(V,T)) = \mathrm{I}(U;T) + \mathrm{I}(U;V \mid T) .$$

```quote
#### Theorem 9 (Chain Rule of Mutual Information) . We have $$I(X,(Y,Z))=I(X,Z)+I(X,Y|Z).$$
```

## Proof

In the source, by writing the mutual information as the divergence between the joint distribution and the product of the marginals and splitting the sum over the values of $T$ and of $V$ given $T$. The first part is $\mathrm{I}(U;T)$ and the second is the [[conditional mutual information]] $\mathrm{I}(U;V \mid T)$.

## Remarks

- The source writes the variables `X`, `Y` and `Z`; here they are $U$, $V$ and $T$, and the pair is written $(V,T)$ as the source writes `(Y,Z)`.
- Read as a rule for learning, the chain rule says that the information in knowing $T$ and then $V$ is the information in $T$ plus the information in $V$ that remains after $T$ is known; the source gives this reading after the theorem.
- The chain rule is what turns the whole-sample [[input-output mutual information]] into a sum over the training examples in [[The individual-sample bound is at least as tight as the input-output bound]].
