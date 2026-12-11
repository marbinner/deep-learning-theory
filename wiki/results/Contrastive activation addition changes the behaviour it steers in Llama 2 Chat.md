---
type: result
summary: In Llama 2 7B and 13B Chat, a steering vector built by contrastive activation addition raised or lowered the prevalence of seven behaviours on multiple-choice questions, and adding it raised the GPT-4-rated open-ended score for six of them.
rigor: empirical
provenance: published
source: "[[panickssery2024steering]]"
locator: "Sections 3 to 9"
assumes: ["[[Contrastive activation addition]]", "[[Evaluation sets of contrastive activation addition]]", "[[Next-token prediction on text]]"]
unreported: [initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Steering vectors]]"]
review: draft
---

In Llama 2 7B Chat and Llama 2 13B Chat, a steering vector built by [[contrastive activation addition]] from multiple-choice contrast pairs of one behaviour changed the behaviour when it was added during inference. For all seven behaviours the paper tests—AI coordination, corrigibility, hallucination, myopic reward, survival instinct, sycophancy and refusal—adding the vector with a positive multiplier increased the prevalence of the behaviour and subtracting it decreased it, on held-out multiple-choice questions. The paper reports that the vectors also changed open-ended generations in the intended direction, as rated by GPT-4 (Section 4.2), with one exception in the paper's Table 4: with no finetuning, the open-ended refusal score is 4.60 under a multiplier of $-1$, 4.62 under $0$ and 4.62 under $+1$ (Table 4).

The effect was largest at layer 13 in the 7B model and at layer 14 or 15 in the 13B model, and a vector taken from layer 13 still steered when it was added at some other layers. CAA also moved the behaviour beyond what a system prompt that asks for it achieved: for most behaviours, adding the vector on top of a positive system prompt raised the score further, and subtracting it lowered the score below that of a negative system prompt. On MMLU, sampled at ten questions from each of 57 subjects, the average probability of the correct answer changed by at most 0.06 from its value of 0.63 under a multiplier of either sign.

```quote
In particular, across all of the seven categories we tested, the addition/subtraction of the steering vectors increased/decreased the prevalence of the behavior, as rated by GPT-4 OpenAI (2023).
```

## Method

The contrast pairs are multiple-choice questions with two answer options, one showing the behaviour and one its opposite, from Anthropic's Advanced AI Risk human-written evaluation dataset, from two sycophancy datasets, and, for hallucination and refusal, from sets generated with GPT-4. The vector is the mean difference of the residual stream activations at the answer-letter token, at one layer. The behaviour is measured on 50 held-out multiple-choice questions per behaviour as the average probability of the answer that matches the behaviour, and in open-ended generation by GPT-4's rating of 50 answers per behaviour on a scale from 1 to 10. The layer is found by sweeping all layers with multipliers of $-1$ and $1$, and the multiplier is then varied at the best layer. The evaluations are on Llama 2 7B Chat and 13B Chat; vectors from the 7B base model are used only to test transfer.

## Remarks

The source reports that larger multipliers degraded the quality of open-ended text, as judged by GPT-4 and by human readers, so the multiplier was kept within a range that balances the two (Section 4.2). It also reports that for three of the seven behaviours CAA steered beyond a supervised finetuning baseline, and it gives a counter-example for refusal, where positive steering on top of finetuning reduced the refusal score (Section 6). The paper does not report how the Llama 2 checkpoints were initialized or trained, and this note lists those parts as unreported.

The seven behaviours are the paper's own; the wiki has no condition note for them, nor for the contrast datasets. The statement is about the models and the behaviour that the paper measured, not about language models in general.
