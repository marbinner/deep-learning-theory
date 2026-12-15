---
type: result
summary: Three estimation methods on over 400 language models agree that, for a fixed compute budget, the optimal model size and number of training tokens grow with the same exponent of about one half.
rigor: empirical
provenance: published
source: "[[hoffmann2022training]]"
locator: "Section 3 and Table 2"
uses: ["[[Compute-optimal allocation of the training budget]]"]
about: ["[[Neural scaling laws]]"]
review: draft
---

For a fixed training compute budget $C$, the model size $p$ and the number of training tokens $n$ that minimise the final loss grow as

$$p \propto C^{0.50}, \qquad n \propto C^{0.50},$$

that is, in approximately equal proportion. The three estimation methods give exponents $(0.50, 0.50)$ from the minimum over training curves, $(0.49, 0.51)$ from IsoFLOP profiles, and $(0.46, 0.54)$ from a parametric fit of the loss. The paper reads the result as saying that current large language models were oversized for their compute budgets, and checks it by training a 70-billion-parameter model on 1.4 trillion tokens: [[Chinchilla]] outperforms [[Gopher]], a 280-billion-parameter model trained at the same compute budget, and even larger models, on nearly every measured evaluation task.

```quote
We find that $a=0.50$ and $b=0.50$—as summarized in Table 2. [...] Again, we fit exponents of the form $N_{opt}\propto C^{a}$ and $D_{opt}\propto C^{b}$ and we find that $a=0.49$ and $b=0.51$—as summarized in Table 2. [...] From this approach, we find that $a=0.46$ and $b=0.54$—as summarized in Table 2. [...] All three approaches suggest that as compute budget increases, model size and the amount of training data should be increased in approximately equal proportions. [...] Our findings suggests that the current generation of large language models are considerably over-sized, given their respective compute budgets, as shown in Figure 1. [...] We test this hypothesis by training a model on the larger end of this range—70B parameters—for 1.4T tokens, due to both dataset and computational efficiency considerations. [...] Both Chinchilla and Gopher have been trained for the same number of FLOPs but differ in the size of the model and the number of training tokens. [...] We directly test this hypothesis by training Chinchilla, a 70B parameter model, and show that it outperforms Gopher and even larger models on nearly every measured evaluation task.
```

> [!notation]
> - $C$ — the training compute budget, in floating point operations, as the source estimates it from the model size and the number of tokens.

## Method

Over 400 models are trained, from under 70 million to over 16 billion parameters and from 5 billion to over 400 billion tokens. The first method varies the number of training steps for each of a family of model sizes, training each model with four cosine schedule lengths that span a factor of sixteen, and reads the envelope of lowest loss at each compute budget. The second varies the model size at nine fixed compute budgets and fits a parabola to the loss against model size at each budget. The third fits a parametric loss with a term for the ideal generative process, a term falling as a power of the model size and a term falling as a power of the number of tokens, and minimises it under $C \approx 6pn$.

## Remarks

- The paper states that the exponents are "in clear contrast to previous work" and attributes part of the difference to the fixed learning-rate schedule and the smaller models of [[kaplan2020scaling]]. It says that intermediate losses of a model trained with a schedule longer than its data are overestimates, which contributes to the conclusion that model size should grow faster than data.
- The paper notes "significant uncertainty extrapolating out many orders of magnitude" and that the parametric fit's exponent is below those of the other two methods because the frontier has negative curvature.
