---
type: result
summary: On noisy in-context linear regression in 20 dimensions, a GPT-2 transformer stays below a fixed error threshold under several symmetric additive label noises up to a noise-dependent threshold.
rigor: empirical
provenance: published
source: "[[cheng2024exploring]]"
locator: "Section 3, Figure 1 and Table 1"
assumes: ["[[Linear in-context regression with additive label noise]]"]
models: ["[[Linear regression]]"]
architectures: ["[[Transformers]]"]
uses: ["[[In-context learning (definition)]]"]
unreported: [initialization, objective, algorithm]
review: draft
---

On [[Linear in-context regression with additive label noise|in-context linear regression with additive label noise]] in dimension $d=20$ with $k=100$ demonstrations, a GPT-2 transformer predicts the query better than least squares, nearest-neighbour and averaged baselines under Gaussian, uniform, exponential and Poisson noise on the demonstration labels. The paper calls satisfactory accuracy normalized squared error at most $0.5$, and estimates robustness thresholds of $0.45$ for Gaussian noise, $1.10$ for uniform noise, $0.39$ for exponential noise and $0.43$ for Poisson noise, beyond which the transformer no longer performs comparably with the clean case. The paper calls these cutoffs thresholds beyond which noise perceptibly degrades performance.

```quote
Furthermore, we can find that under symmetric noises (Gaussian, Uniform, Exponential, Poisson), transformers exhibit better performance in comparison to other baselines. Besides, when confronted with higher noise levels, the ICL model exhibits a challenge in ignoring label noise. This observation aligns with intuition, as inference in noisy linear regression mirrors the least squares solution with appropriately structured $L_{2}$ regularization.
Additionally, upon introducing Multiplicative and Salt&Pepper noise, we observe that the transformer model does not perform well (worse than baselines and zero estimators). This discrepancy suggests that transformer models might not generalize well to noise that deviates significantly from the symmetric or discrete distributions typically encountered in natural data.

Finally, we also find that there may exist a distinct threshold for each noise type, beyond which the transformer model’s performance cannot outperform baselines. Once the noise level, denoted as $\sigma$, surpasses this threshold, the noise perceptibly impacts the model, rendering it non-negligible in its influence on performance. Through extensive evaluations, we can estimate such thresholds for different noise distributions and summarize them in Table 1.
```

## Method

Empirical. [[cheng2024exploring]] train a GPT-2 model with 12 layers, 8 attention heads and embedding dimension 256 on 10,000 prompts, each with 100 demonstrations in dimension 20, using curriculum learning that increases the input dimension from a low value to 20 (Sections 3 and 4). They evaluate normalized squared error averaged over five independent experiments and compare with least squares, nearest-neighbour and averaged estimators (Section 3). The paper names no optimizer, learning rate, initialization or explicit training objective.

## Remarks

- The statement is about a single synthetic function class and one trained model family; it does not say that pretrained language models tolerate demonstration noise in the same way.
- The source also evaluates multiplicative and salt-and-pepper noise (Section 3); these are outside the additive-noise condition [[Linear in-context regression with additive label noise]] that the statement assumes, and the source reports that under them the transformer performs worse than the baselines and the zero estimator.
- The noise is independent additive noise on each demonstration, not labels supplied by several noisy demonstrators with overlap. Nothing in the experiment varies or measures the relative reliability of label sources.
