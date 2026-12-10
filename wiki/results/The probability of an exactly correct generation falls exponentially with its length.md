---
type: result
summary: If a next-token model errs with probability ε at every position given the correct prefix, the probability that a generation of T tokens is exactly correct is about (1-ε) to the power T.
rigor: heuristic
provenance: published
source: "[[bachmann2024pitfalls]]"
locator: "Failure 1, Section 3"
independent-of: [data, target, architecture, initialization, objective, algorithm, regime]
shows: ["[[Compounding of errors]]"]
quantity: ["[[Probability of an exactly correct generation]]"]
review: draft
---

Let a next-token model generate a response $r = (r_1, \dots, r_T)$ of $T$ tokens after a prefix $u$, one token at a time, and suppose that at every position it errs with the same probability $\varepsilon$ when it is given the correct prefix:

$$\mathbb{P}\bigl( \hat r_t \neq r_t \mid u, r_{<t}; \theta \bigr) \approx \varepsilon \qquad \text{for every } t \in [T].$$

Then the [[probability of an exactly correct generation]] is about

$$\mathbb{P}\bigl( \hat r = r \mid u; \theta \bigr) \approx \exp\bigl( T \log(1-\varepsilon) \bigr).$$

The statement is a consequence of the chain rule alone: it holds whatever the data, the target, the architecture, the initialization, the objective, the algorithm and the regime are, because it is about the model's conditionals and not about how they were obtained.

```quote
Consider a model $\texttt{LM}_{\theta}$, prefix $\bm{p}$ and a unique ground truth response $\bm{r}$ such that the next-token error obeys $$\forall i\leq L_{\texttt{resp}},\;{\texttt{LM}}_{\theta}\left(\hat{r}_{i}\neq{r}_{i};\bm{p},\bm{r}_{<i}\right)\approx\epsilon.$$ [...] Then, for $\hat{\bm{r}}\stackrel{{\scriptstyle\mathclap{\mbox{{\tiny\tt ag}}}}}{{\sim}}{\texttt{LM}}_{\theta}(\cdot\;;\bm{p})$ the probability that the generated response exactly matches the ground truth $\bm{r}$ obeys $$\mathbb{P}(\hat{\bm{r}}=\bm{r})\approx(1-\epsilon)^{L_{\texttt{resp}}}.$$
```

> [!notation]
> - $\varepsilon$ — the per-step error rate of the predictor, measured on the inputs that the target induces.

## Derivation

A generation is exactly correct only if the model is right at every position along the correct prefix, and the probability of that is the product of the conditional probabilities of the correct token at each position:

$$\mathbb{P}\bigl( \hat r = r \mid u; \theta \bigr) = \prod_{t \in [T]} \mathbb{P}\bigl( \hat r_t = r_t \mid u, r_{<t}; \theta \bigr) = \prod_{t \in [T]} \bigl( 1 - \varepsilon \bigr) = \exp\bigl( T \log(1-\varepsilon) \bigr).$$

The product is over the correct prefix at every step, because the generation is already wrong as soon as one token differs; what happens after a mistake does not enter the event. The source writes the relation with $\approx$ because it assumes only that the per-token error is approximately the same at every position, and the identity is exact when it is exactly $\varepsilon$ there.

## Remarks

- The source calls this the snowballing failure and presents it as a minimal formalization rather than a theorem about trained models: it assumes that the per-token error is small on the correct prefixes and says nothing about whether training finds such a model (Section 3).
- The source argues that the statement shows a failure of inference and not of learning: a model that has learned a good plan may still fail to execute it, and a post-hoc wrapper that verifies and backtracks could in principle elicit the plan (Section 3). It then shows a different failure, in which teacher-forced training does not learn an accurate per-token predictor at all (Section 4).
- The quantity is the probability that the whole response is right. It is not the expected fraction of wrong tokens: a per-token error of $\varepsilon$ is a fraction that adds up over the positions, while the probability of an exact response is a product, so the two grow with the length in different ways. A per-token accuracy of 0.99 gives a probability of about 0.13 that a response of 200 tokens is exactly right.
- The source writes the response length as `L_resp` and the error rate as `ε`; this note writes the length $T$, because $L$ is the wiki's depth.
