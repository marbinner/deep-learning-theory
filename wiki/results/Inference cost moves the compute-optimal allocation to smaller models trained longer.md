---
type: result
summary: Minimizing training and inference compute together at a fixed pretraining loss and a fixed inference demand moves the optimal allocation to smaller models trained on more tokens, the larger the inference demand.
rigor: heuristic
provenance: published
source: "[[sardana2024beyond]]"
locator: "Section 2, Eq. (3), and Figure 2"
assumes: ["[[Next-token prediction on text]]", "[[The loss follows the three-term Chinchilla form]]", "[[The inference demand is fixed and independent of the model size]]"]
uses: ["[[Compute-optimal allocation scales parameters and data equally]]"]
architectures: ["[[Transformers]]"]
about: ["[[Overtraining small models]]"]
review: draft
---

With a pretraining loss of $\ell_{\mathrm{q}}$ fixed and an inference demand of $D_{\mathrm{inf}}$ tokens, the allocation $(p, n)$ that minimizes the total FLOPs

$$C_{\mathrm{tot}}(p, n) = 6\,p\,n + 2\,p\,D_{\mathrm{inf}}$$

subject to the Chinchilla loss law $R(p, n) = \ell_{\mathrm{q}}$ of [[The loss follows the three-term Chinchilla form]] lies at a smaller model trained on more tokens than the compute-optimal allocation of [[Compute-optimal allocation scales parameters and data equally]], and the shift grows with $D_{\mathrm{inf}}$. With no inference demand the optimum is the Chinchilla one. At an inference demand of $10^{11}$ tokens the optimum for a 7B-Chinchilla-quality model is a 6B model on $1.18\times$ the data; at $10^{13}$ inference tokens, for a 30B-Chinchilla-quality model, it is a 13.6B model on $2.84\times$ the data, saving 28 per cent of the total FLOPs. The optimum has no general closed form and is computed numerically (Appendix A of the source).

> [!notation]
> - $\ell_{\mathrm{q}}$ — the target pretraining loss, the quality the allocation is required to reach.
> - $D_{\mathrm{inf}}$ — the inference demand: the total number of tokens, input and output, served over the lifetime of the model.
> - $C_{\mathrm{tot}}$ — the total compute: the training FLOPs plus the inference FLOPs of the whole demand.

```quote
We again use the approximations for FLOPs for transformer models, reducing the above equation to: [...] When inference usage is significantly less than the number of pre-training tokens, Chinchilla models are essentially compute-optimal. However, as demand increases, inference costs becomes a significant factor. For a 7B-Chinchilla-quality model with an inference demand of $10^{11}$ tokens, our formula suggests the compute-optimal method is to train a 6B parameter model on 1.18$\times$ the original (Chinchilla-prescribed) amount of data. [...] An LLM developer that expects a 30B-Chinchilla-quality model will see $10^{13}$ tokens during inference can reduce their total FLOPs by 28% by training a 13.6B model on 2.84$\times$ the data.
```

## Derivation

The training cost is $6 p n$ FLOPs and the inference cost $2 p$ per token, so the total is $6 p n + 2 p D_{\mathrm{inf}}$ under the loss constraint; the source solves the first-order conditions by Lagrange multipliers and finds that the training tokens satisfy an equation with no general analytic solution, so the optimum is found numerically by Newton root-finding ([[No analytic solution for the inference-aware compute-optimal allocation]], Appendix A of the source). The source notes that the problem is the converse of the Chinchilla one: there the compute budget is fixed and the loss minimized, here the loss and the demand are fixed and the compute minimized.

## Remarks

- The analysis assumes that, conditioned on the pretraining loss, the inference demand is independent of the model size and can be estimated before training ([[The inference demand is fixed and independent of the model size]]); the source notes that smaller models of equivalent quality may in practice see more demand because of lower latency (Section 2).
- The FLOP counts use the standard approximations of $6p$ FLOPs per training token and $2p$ per inference token, as the source states them, citing Kaplan et al. (2020) (Section 2); the source does not say what these approximations leave out. The source's Section 6 replaces them with a dollar-cost model with separate utilization rates for training, inference input and inference output, where the shift towards smaller models is larger, because a generated token runs at about 1 per cent model FLOPs utilization against 40 to 60 per cent for training ([[Inference cost is lower than training cost, so a smaller model can cost less in total]]).
- The coefficients of the loss law are those of the Chinchilla paper, which the source says depend on the dataset and the architecture; the numbers of the second paragraph are the source's own calculations with them.
- The source's Section 5 shows that fitting the Chinchilla coefficients only on runs of at most 100 tokens per parameter overestimates the benefit of additional tokens at extreme ratios, so the loss a given demand buys at very high multipliers is smaller than this calculation says ([[Chinchilla-fitted coefficients overestimate the value of tokens at extreme ratios]]).