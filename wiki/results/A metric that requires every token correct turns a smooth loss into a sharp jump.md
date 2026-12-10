---
type: result
summary: If the per-token loss falls as a power law and tokens are scored independently, a metric that requires every token correct reports the T-th power of a smooth curve, so one loss fall looks sharper on longer targets.
rigor: heuristic
provenance: published
source: "[[schaeffer2023emergent]]"
locator: "Section 2"
about: ["[[Origin of abrupt capability transitions]]", "[[Emergent capabilities]]"]
assumes: ["[[Power-law scaling of the per-token test loss]]"]
uses: ["[[Power-law scaling of the test loss]]"]
independent-of: [data, architecture, initialization, objective, algorithm]
review: draft
---

Let a model with $p$ parameters be scored on a target of $T$ tokens, and let its per-token test loss $R$ obey the [[Power-law scaling of the per-token test loss|power-law fall of the per-token test loss]] in $p$,

$$R(p) = c\,p^{-\alpha},$$

with $c > 0$ and $\alpha > 0$. Then the probability that a single token is correct is $\exp(-R(p))$, and if the tokens are scored independently, the probability that all $T$ tokens are correct is the product of the $T$ per-token probabilities,

$$\exp\bigl(-T R(p)\bigr).$$

A metric that requires every token correct therefore reports the per-token probability raised to the power $T$, which rises from $0$ to $1$ as $R$ falls: for a longer target the same fall in $R$ produces a curve that is the sharper. A metric that grows linearly in the per-token error, such as token edit distance, instead reports

$$T\bigl(1 - \exp(-R(p))\bigr),$$

which follows the fall of $R$ smoothly with no power to sharpen it.

> [!notation]
> - $T$ — the number of tokens in the target sequence.

```quote
To expound, suppose that within a model family, the test loss falls smoothly, continuously and predictably with the number of model parameters. [...] For concreteness, suppose we have a model family of different numbers of parameters $N>0$ and assume that each model’s per-token cross entropy falls as a power law with the number of parameters $N$ for constants $c>0,\alpha<0$ (Fig. 2A): $$\mathcal{L}_{CE}(N)=\Big(\frac{N}{c}\Big)^{\alpha}$$ [...] Suppose the researcher then chooses a metric that requires selecting $L$ tokens correctly. [...] While the independence assumption is not true, the approximation yields results qualitatively matching the observed emergence claims., the probability of scoring $1$ is: $$\text{Accuracy}(N)\approx p_{N}(\text{single token correct})^{\text{num. of tokens}}=\exp\Big(-(N/c)^{\alpha}\Big)^{L}$$
```

## Derivation

The per-token probability of selecting the correct token is the exponential of the negative per-token cross-entropy, $\exp(-R(p))$. Under the approximation that the correctness of the tokens is independent, the probability that all $T$ tokens are correct is the product of the $T$ per-token probabilities, which is $\exp(-T R(p))$. A metric that scores the whole target, such as exact string match or accuracy on a multi-digit answer, is therefore a nonlinear function of the per-token probability: a per-token error that falls as a power law in $p$ becomes, after the $T$-th power, a curve whose rise is confined to a narrower range of $p$ the larger $T$ is. Token edit distance counts substitutions, additions and deletions, so its expectation is approximately $T$ times the per-token error probability, $T(1-\exp(-R(p)))$, and it inherits the smooth fall of $R$ without a power.

The source presents the power law as an illustration and says that it does not require this functional form (Section 2); the result above is therefore stated under the [[Power-law scaling of the per-token test loss|power-law case]] that the source writes down, and not for every smooth fall of the per-token loss. The derivation is also an approximation in the independence of the tokens: the source notes that the assumption is not true and that it yields results qualitatively matching the observed emergence claims (Section 2, footnote 1).

## Remarks

- The source writes the number of parameters as `N`, the per-token cross-entropy as `\mathcal{L}_{CE}`, the number of tokens required correct as `L`, and the exponent as a negative `\alpha`. This note uses $p$ for the number of parameters (the wiki's symbol), $R$ for the per-token test loss, $T$ for the number of tokens in the target, and a positive $\alpha$ in $c\,p^{-\alpha}$, which is the source's `(N/c)^{\alpha}` with a negative exponent written with a positive one.
- The measured curve is also limited by the resolution of the test set: the source gives the resolution as one over the number of test tokens, which is the number of test targets times the target length, so a small per-token improvement can be invisible in a metric that requires every token correct (Appendix A.1).
- This is a statement about a metric applied to given model outputs, not about what the model can do. It says that a smooth improvement in the per-token distribution can be reported as a sharp jump; it does not say that every jump is of this kind.
