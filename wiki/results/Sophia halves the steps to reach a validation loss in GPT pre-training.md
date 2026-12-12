---
type: result
summary: In pre-training GPT-2 models of 125M to 770M parameters on OpenWebText and GPT-NeoX models of 1.5B and 6.6B on the Pile, Sophia reaches the validation loss of AdamW with about half the number of steps, total compute and wall-clock time.
rigor: empirical
provenance: published
source: "[[liu2024sophia]]"
locator: "Section 3.3, Figures 1, 4 and 5"
assumes: ["[[Pretraining on OpenWebText and the Pile]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[Sophia]]", "[[AdamW]]"]
unreported: [initialization, regime]
architectures: ["[[Transformers]]"]
about: ["[[Second-order optimization in deep learning]]"]
review: draft
---

In the pre-training of autoregressive GPT-2 models of 125M, 355M and 770M parameters on OpenWebText, and GPT-NeoX models of 1.5B and 6.6B parameters on the Pile, with the cross-entropy of the next token, [[Sophia]] (both the Sophia-H and the Sophia-G estimator) reached a lower validation loss than [[AdamW]], Lion and AdaHessian at the same number of steps, and reached the same validation loss with half the number of steps, half the total compute and half the wall-clock time, which is the source's criterion for a 2x speed-up. The gap between Sophia and AdamW grows as the models scale up. At 100K steps the 540M model trained by Sophia-H has a smaller validation loss than the 770M model trained by AdamW. At the same number of steps the models pre-trained with Sophia had better few-shot accuracy than those pre-trained with AdamW and Lion on most SuperGLUE subtasks, on the three models the source evaluated downstream: GPT-2 medium, GPT-2 large and GPT-NeoX 1.5B.

```quote
Figure 5 illustrates the validation loss curve (token-level log perplexity) on OpenWebText or the Pile with the same number of steps. Sophia-H and Sophia-G consistently achieve better validation loss than AdamW, Lion, and AdaHessian, while Sophia-G is better than Sophia-H. [...] As can be observed in Figure 1 (a)(b)(c), Sophia-H and Sophia-G achieve a 2x speedup compared with AdamW and Lion across different model sizes. [...] Moreover, the 540M model trained by Sophia-H has smaller loss than the 770M model trained by AdamW.
```

## Method

The models are GPT-2 small, medium and large (125M, 355M, 770M parameters) with context length 1024, trained on OpenWebText, and GPT-NeoX 1.5B and 6.6B with context length 2048, trained on the Pile. The target is next-token prediction and the objective its cross-entropy, both in bfloat16. Batch sizes are 480 for GPT-2 and 512 for GPT-NeoX 1.5B and 1024 for GPT-NeoX 6.6B, per Appendix B.2; Section 3.1 of the source says 2048 for GPT-NeoX. The learning rate follows a cosine schedule to 0.05 of its peak, with gradient clipping by norm at 1.0 and a 2K-step warm-up. Sophia uses $\beta_1 = 0.96$, $\beta_2 = 0.99$, a small constant of $10^{-12}$ in the denominator and the diagonal Hessian estimated every ten steps, on a subset of 32 examples (Sophia-H) or 240 (Sophia-G) of each batch. All hyperparameters of the baselines except the peak learning rate are tuned with grid search on a 30M GPT-2 trained for 50K steps and kept for the larger models; the peak learning rates are searched per size, by grid search at 125M and 355M and by increase-to-blow-up above; Sophia's are tuned on the same protocol, with $\gamma$ and the peak learning rate tuned jointly, giving $\gamma = 0.01$ for Sophia-H and $\gamma = 0.05$ for Sophia-G. The comparison follows the source's criterion: the baseline run for a budget of steps with hyperparameters tuned for that budget, against the faster optimizer run for half that budget. The validation loss is the token-level log perplexity on OpenWebText or the Pile; few-shot accuracy is greedy 2-shot on SuperGLUE, averaged over 5 prompts. The models are decoder-only transformers ([[Transformers]]): GPT-2 as released by Radford et al. (2019), and the GPT-NeoX architecture of Black et al. (2022) at the two sizes trained here.

## Remarks

- The result covers these five model sizes on these two corpora; the scaling-law comparison also uses a 540M GPT-2, which the source introduces for that purpose and is not one of the five. The source did not compare with AdamW and Lion above 6.6B parameters, for lack of resources (Appendix C), and evaluated downstream only on four SuperGLUE subtasks, which it says is partly due to the limited model size (Appendix C).
- The comparison is against AdamW, Lion and AdaHessian as the source tuned them. The source's criterion compares a baseline tuned for a budget of steps with the faster optimizer run for half that budget, and says the tuning of the faster optimizer matters less because only the existence of a good set of its hyperparameters is needed (Section 3.2).
- Sophia-H uses a Hessian-vector product estimator and Sophia-G a Gauss-Newton-Bartlett estimator; both estimate the diagonal Hessian only every $k = 10$ steps, and Sophia-G was better than Sophia-H at the three sizes where the source ran both, 125M, 355M and 770M (Figure 5).
