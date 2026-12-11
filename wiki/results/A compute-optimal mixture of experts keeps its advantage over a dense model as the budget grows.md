---
type: result
summary: "Under an allocation that minimizes the fitted law at a fixed FLOP budget, a mixture of experts stays more efficient than a dense Transformer at every budget, and the gap widens as the budget grows."
rigor: empirical
provenance: published
source: "[[krajewski2024scaling]]"
locator: "Section 6.2, Table 2 and Section 6.3, Figure 1"
assumes: ["[[Mixture of experts layer]]", "[[C4]]", "[[Next-token prediction on text]]", "[[Cross-entropy of the next token]]", "[[AdamW]]", "[[A truncated normal initialization with reduced scale]]", "[[The dataset is effectively infinite]]", "[[Expert choice routing]]"]
architectures: ["[[Transformers]]"]
uses: ["[[Granularity of a mixture of experts]]", "[[A mixture of experts follows a power law in parameters, tokens and granularity]]"]
excludes: ["[[Saturation of the benefit of routing]]"]
about: ["[[Scaling laws for mixture of experts]]"]
review: draft
---

Minimize the fitted law of [[A mixture of experts follows a power law in parameters, tokens and granularity]] over the number of parameters $p$, the number of training tokens $D$ and the granularity $G$, subject to the training compute. The compute is the FLOP count of the run, which grows with $G$ because the router scores every expert, and the optimum is found by a one-dimensional search under the source's assumption that the depth is proportional to the width. The optimum has a granularity that rises with the budget: 8 at a budget of about $3 \times 10^{18}$ FLOPs, 16 at $2 \times 10^{20}$ and $1.4 \times 10^{21}$, 32 at $6 \times 10^{21}$ and $4 \times 10^{23}$, and 64 at $6 \times 10^{24}$ and $5 \times 10^{25}$. The number of tokens at the optimum grows with the parameters, from 4.4 billion tokens for a model of 6.4 billion non-embedding parameters to 7.9 trillion for one of 64 trillion. So a mixture of experts is not trained best with an expert the size of the feed-forward layer that it replaces.

At this allocation the mixture of experts is more efficient than the dense Transformer at every budget that the fit covers: the dense model needs about 20 times the compute of the mixture of experts to reach the same loss at a budget of $10^{20}$ FLOPs, and more than 40 times as much beyond $10^{25}$. The [[Saturation of the benefit of routing|advantage of routing]] therefore does not vanish as the model grows when the number of tokens is chosen with the size, and the source states that its conclusion differs from the cutoff of [[clark2022unified]] because that study did not vary the number of training tokens.

```quote
Contrary to the results from Clark et al. (2022), in Figure 1 we can see, that Mixture-of-Experts can be always considered more efficient than dense Transformers, regardless of the model size. According to our previous observations from Section 5.5, MoE models scale better with optimal training. However, for short training schedules, they may under-perform dense models. This means that for constant training time and increasing model size, there exists a point where both models will become very under-trained, in which scenario dense models surpass MoE. This shows why in Clark et al. (2022), where varying the number of training tokens has not been considered, MoE was predicted to be under-performing for models bigger than $1T$. However, when all training hyper-parameters $N,D,G$ are properly selected to be compute-optimal for each model, the gap between dense and sparse models only increases as we scale.
```

## Method

The allocation uses the fitted law of the previous result for both model families, with the coefficients of Table 1, and the FLOP count of the source's Eq. (10): the compute per block is the active parameters of the attention and the experts plus a routing term proportional to the granularity, times the number of tokens and the number of blocks, with the two FLOP constants assumed rather than measured: $6$ for each active parameter, taken from the dense scaling-law study it follows, and $14$ for the routing term, chosen within the range 6 to 20 that the paper says the implementation may give (Appendix E). The optimization assumes that the model width is 64 times the number of blocks. The uncertainty of the optimum is estimated by bootstrapping the runs and reporting the 10th and 90th percentiles (Appendix C); the dense model is optimized in the same way, over its parameters and tokens.

## Remarks

- The result is a consequence of two fitted laws, one for each architecture, and not of a run at the sizes it predicts: the largest budget it reports, $5 \times 10^{25}$ FLOPs, is far beyond the runs that the fits rest on, which reach 130 billion tokens and 3.7 billion parameters.
- The source reads the difference from the cutoff of [[clark2022unified]] as the effect of the fixed training duration: it says that for a constant training time and a growing model both families become undertrained, and that the dense model wins there, which it says is the regime of the earlier study (Section 6.3).
- The advantage depends on the FLOP model of routing: the source says that the exact cost of granularity depends on the training setup, the hardware and the implementation, and that a higher granularity costs more in communication and memory (Section 6.1 and Section 7).
- The optimum is computed for one expansion rate, 64, and for one corpus; the source says that the expansion rate is chosen for hardware reasons and leaves a joint fit over it to future work.
