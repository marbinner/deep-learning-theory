---
type: result
summary: Across arithmetic, equations, longest increasing subsequence and edit distance, transformers trained with chain-of-thought demonstrations reach near-perfect accuracy where those trained to answer directly fail.
rigor: empirical
provenance: published
source: "[[feng2023revealing]]"
locator: "Section 5, Figure 2"
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Chain-of-thought expressivity]]"]
review: draft
---

Four tasks are trained in two ways: on datasets whose examples carry intermediate steps (the chain-of-thought datasets) and on the same examples with the intermediate steps removed (the direct datasets). The models are standard transformers with hidden dimension $256$ and four heads, trained with AdamW for 100 epochs on a million examples per task, and the metric is test accuracy. The following is measured, over five repetitions with error bars reported.

- On arithmetic expression evaluation, linear equation solving, longest increasing subsequence and edit distance, three-layer transformers trained on chain-of-thought datasets reach near-perfect accuracy at every difficulty level tested (up to 6 operators, 5 variables, 100-element sequences and two strings of average length 20 tokens), while transformers trained on direct datasets perform much worse even at larger depths, and their accuracy drops as the input length grows.
- For equations of 5 variables, perfect accuracy means generating a correct chain of roughly 500 tokens for every input.
- On corrupted arithmetic data, where 30% of the intermediate steps are omitted and a further 30% of the remaining steps are single-token corrupted, the three-layer chain-of-thought model keeps more than 95% accuracy.
- Trained on arithmetic with 1 to 15 operators, the three-layer model still performs well when tested on expressions with 16 to 18 operators.

The companion paper measures the same contrast on modular addition, permutation composition in $S_5$, iterated squaring and the circuit value problem, training from scratch on fresh synthetic data: for the three problems conjectured to need serial computation, chain of thought beats a hint baseline and the direct baseline by a large margin, especially at low depth, while modular addition, which is in `TC0`, does not need it ([[li2024chain]], Section 4).

```quote
From these results, one can easily see that 3-layer Transformers with CoT already achieve near-perfect performance on all tasks for all difficulty levels, which is consistent to Theorems 3.3, 3.4 and 4.7 and may further imply that they can learn better solutions with fewer model depth than our constructions. [...] In contrast, models trained on direct datasets perform much worse even when using larger depths (particularly on the Equation task).
```

## Method

Empirical. [[feng2023revealing]] train a standard transformer with hidden dimension $256$ and four heads with AdamW for 100 epochs on one million examples per task, once on the chain-of-thought dataset and once on the direct dataset with the same examples and the intermediate steps removed, and measure test accuracy over five repetitions (Section 5 of the source); the metric is the accuracy of the generated answer, with the chain-of-thought models generating token by token until the End-of-Sentence token. The probability of predicting every token of a given chain, a lower bound on the ideal autoregressive metric, is the metric of the experiments of [[li2024chain]], not of this source.

## Remarks

- The source does not report how the weights are initialized, nor the objective beyond the negative log-likelihood on the chain-of-thought and answer tokens (process supervision) for the chain-of-thought datasets and on the answer tokens for the direct datasets; the chain-of-thought loss also supervises more tokens, which [[li2024chain]] names as a statistical advantage of the chain-of-thought setting over the base setting. The hint setting of [[li2024chain]] is designed to separate the extra labels from the extra computation, and the chain still wins on the serial tasks.
- These are small synthetic models and tasks; the experiment does not measure language models. The accuracy of a generated chain — the probability of predicting every token of a given chain, which [[li2024chain]] notes is a lower bound on the ideal autoregressive metric — is the metric of the experiments of [[li2024chain]]; this source measures the accuracy of the generated answer.
- The empirical finding is consistent with the constructions of [[feng2023revealing]] (Theorems 3.3, 3.4, 4.7) and with [[li2024chain]] (Theorem 3.3), but it is a measurement, not a proof that training finds those constructions.