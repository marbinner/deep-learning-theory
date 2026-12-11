---
type: result
summary: In GPT-2 XL, corrupting the subject token of a factual prompt lowers the correct object's probability by 18.6 points on average, and a restored state at layer 15 of the last subject token recovers 8.7, mainly through the MLP.
rigor: empirical
provenance: published
source: "[[meng2022locating]]"
locator: "Section 2.2, Causal Tracing Results"
assumes: ["[[Factual recall task]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, algorithm]
quantity: ["[[Indirect effect of a mediator]]"]
about: ["[[Activation patching]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On [[factual recall task|factual recall]] prompts in [[GPT-2]] XL, an autoregressive transformer with 48 layers, corrupting the subject tokens by adding Gaussian noise lowers the probability of the correct object by 18.6 percentage points on average. Restoring one hidden state from the clean run into the corrupted run recovers 8.7 points on average at layer 15 of the last subject token. At that early site the restored MLP contributions reach 6.6 points and the restored attention contributions 1.6 points, so the effect is carried mainly by the MLP modules. Attention is more important at the last token of the prompt.

```quote
Figure 2 plots the AIE of the internal components of GPT-2 XL (1.5B parameters). The ATE of this experiment is 18.6%, and we note that a large portion of the effect is mediated by strongly causal individual states (AIE=8.7% at layer 15) at the last subject token. The presence of strong causal states at a late site immediately before the prediction is unsurprising, but their emergence at an early site at the last token of the subject is a new discovery. [...] Decomposing the causal effects of contributions of MLP and attention modules (Figure 1fg and Figure 2bc) suggests a decisive role for MLP modules at the early site: MLP contributions peak at AIE 6.6%, while attention at the last subject token is only AIE 1.6%; attention is more important at the last token of the prompt.
```

## Method

The method is causal tracing, a form of activation patching. The source takes 1000 factual prompts that GPT-2 XL completes with the correct object, runs the model on each and caches every hidden state, then runs it again with Gaussian noise added to the embeddings of the tokens of the subject, with a standard deviation three times that of the token embeddings over a body of text. Each corrupted run is repeated ten times with fresh noise, and the correct object's probability falls on average from 27.0% to 8.47%. It then restores one hidden state at a time from the clean run into the corrupted run and records the probability of the correct object. The average total effect is the drop in that probability under corruption, and the average indirect effect of a state is the amount that restoring it recovers. For the MLP and attention contributions the source restores runs of ten adjacent layers at once, because single MLP or attention states have negligible effect on their own, and reports the effect at the middle of the run.

## Remarks

The numbers are averages over prompts and over ten corruptions of each prompt, and Appendix B plots the mean causal traces with 95% confidence intervals (Figure 7), which confirm that the peak and non-peak effects differ significantly at both early and late sites. The localization is a statement about where the computation happens, not about what it computes: the paper states the mechanism, that middle-layer MLPs act as key-value memories, as a hypothesis and tests it by editing the weights rather than by reading the causal trace alone. The paper finds the same pattern in GPT-J and GPT-NeoX and across GPT-2 sizes, with the peak layers differing between models. It notes that the last token of the subject is not always the decisive one: in some prompts an earlier token of the subject carries the effect (Appendix B.4).
