---
type: result
summary: Training a GPT-2 transformer on linear-regression prompts with Gaussian label noise improves in-context robustness to larger Gaussian noise at test time for standard and small model sizes.
rigor: empirical
provenance: published
source: "[[cheng2024exploring]]"
locator: "Section 4, Figure 3"
assumes: ["[[Linear in-context regression with additive label noise]]"]
models: ["[[Linear regression]]"]
architectures: ["[[Transformers]]"]
uses: ["[[In-context learning (definition)]]"]
unreported: [initialization, objective, algorithm]
review: draft
---

On [[Linear in-context regression with additive label noise|in-context linear regression with additive label noise]] in dimension $d=20$, training a GPT-2 transformer on prompts whose labels carry independent Gaussian noise of standard deviation $\sigma_{\mathrm{train}}\in\{0.2,0.4,0.6,0.8,1\}$ gives lower prediction error at test-time Gaussian noise $\sigma_{\mathrm{test}}>0.5$ than training without noise. The improvement appears for the standard and small model sizes and shrinks for the tiny model. At small test noise, $\sigma_{\mathrm{test}}=0$, the larger training noise leaves performance similar to training without noise for the standard and small models but lowers it notably for the tiny model.

```quote
Robustness improved with training label noises Intriguingly, we find that adding label noises in the training dataset can indeed improve the robustness of Transformers during ICL inference. Specifically, taking the case of standard model size as an example (the first row), though the performance of different models with small test noise $\sigma_{test}<0.5$ is small, when the test noise increases $\sigma_{test}>0.5$, the models trained with noises (red lines) outperforms the models trained without noise and with small noise ($\sigma_{train}<0.2$, blue lines) significantly. Similar phenomena are also observed in smaller model sizes, though the improvement of robustness exhibited in large test noises is relatively decreased.

Besides, we can also observe that for smaller test noises and the natural case ($\sigma_{test}=0$), the performance of models trained with large training noises is similar to the vanilla cases for larger model sizes (standard and small), but decreases notably for tiny model size, showing the importance on the model capacity in learning with noisy labels. The conclusion is consistent with training with LLMs, where training with noisy corpus can still help the model generalize well and be robust against noisy labels during ICL (Min et al., 2022) given the large size of the model.
```

## Method

Empirical. [[cheng2024exploring]] use the same GPT-2 architecture and 20-dimensional linear regression task as in the first experiment, with model sizes standard (12 layers, 8 heads, embedding 256), small (6 layers, 4 heads, embedding 128) and tiny (3 layers, 2 heads, embedding 64). They train with $\sigma_{\mathrm{train}}$ from 0.2 to 1 and evaluate at $\sigma_{\mathrm{test}}$ from 0.2 to 1, averaging over 1,280 repetitions with the same prompts across models (Section 4). The optimizer, learning rate, initialization and explicit training objective are not reported.

## Remarks

- The result is about augmenting the training prompts with Gaussian noise of a single noise level, not about training with labels from several unreliable demonstrators.
- The source finds that the noisy training runs converge by about 30,000 steps, with larger initial loss than for the noiseless training runs.
