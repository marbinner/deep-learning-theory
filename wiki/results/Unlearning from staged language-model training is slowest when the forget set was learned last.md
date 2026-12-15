---
type: result
summary: In post-training, a model unlearned by gradient ascent, NPO or SimNPO loses accuracy slowest on the forget set when the forget set was the last stage of its training; the effect holds at further learning rates and under a cosine schedule.
rigor: empirical
provenance: published
source: "[[yu2025impossibility]]"
locator: "Section 4.2, Table 1 and Figure 3"
assumes: ["[[Gradient ascent on the forget set]]", "[[Supervised finetuning of language models on instruction and question-answer pairs]]", "[[Staged finetuning of language models on four post-training datasets]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization, objective]
about: ["[[Cost of repeated deletions]]"]
review: draft
---

A pretrained language model is finetuned on the same four datasets in four different orders, the safety dataset $S_U$ that will be unlearned entering at position $p \in \{1, 2, 3, 4\}$ of the sequence, and each finetuned model is then unlearned with gradient ascent, NPO or SimNPO. In all except one case the source reports, the model whose safety stage came last — the one where unlearning immediately follows learning the forget set — unlearns slowest: its forget score after one epoch of unlearning is lower than that of the models that learned the forget set earlier. The source names this the recency effect, and shows in its Appendix H that it holds at three further learning rates and under a cosine-annealing schedule on Qwen2.5-1.5B, and at large learning rates for Llama3.1-8B.

```quote
In all except one cases, we find that unlearning proceeds slowest when it immediately follows the corresponding learning (see Table 1). [...] We call it a recency effect, because for this path there is no intermediate finetuning of retained data between the learning and unlearning of the forget set $S_{U}$. Figure 1 further shows that recency effect occurs throughout the unlearning process, including the very first few gradient updates.
```

## Method

The source finetunes five pretrained base models — Qwen2.5-1.5B, Qwen2.5-14B, Llama3.2-1B, Llama3.1-8B and Llama2-13B — on four datasets: instruction tuning on Instruct-SkillMix (4k pairs, 10 epochs), fictitious-knowledge adaptation on TOFU (4k pairs, 4 epochs), mathematical reasoning on GSM8K responses rewritten by GPT-4o (8k examples, 2 epochs), and safety behaviour on a synthetic refusal dataset $S_U$ (4.5k examples, 2 epochs). The finetuning runs with LoRA in FP32 precision and the AdamW optimizer, with a Warmup-with-Stable-Decay learning-rate scheduler for the figures in the main text. The source never states the finetuning loss itself — it names the unlearning losses (gradient ascent, NPO, SimNPO) but not the objective each training stage minimises — so the objective is left under `unreported`. The relative order of the first three stages is fixed and the safety stage takes each of the four positions $p$, giving four finetuned models per base model. Each is unlearned on $S_U$ by gradient ascent, NPO or SimNPO with a learning rate of $1\times 10^{-5}$, except $5\times 10^{-6}$ for Llama2-13B and Qwen2.5-14B. The forget score is the decrease of the average log probability of the refusal response and 20 similar rephrasings after one epoch of unlearning; a higher forget score means faster unlearning. The recency effect is read off Table 1: in thirteen of the fifteen model-by-algorithm cases the $p=4$ row has the lowest forget score of the four positions. The two exceptions are Qwen2.5-1.5B with SimNPO, whose $p=4$ row reads $1.893$ against $0.738$ at $p=1$, and Qwen2.5-14B with SimNPO, whose $p=4$ row reads $0.991$ against $0.24$ at $p=1$; the source counts one exception, Qwen2.5-1.5B paired with SimNPO, and says its $p=4$ forget score is still lower than average. Appendix H repeats the pipeline with a cosine-annealing schedule and at three further learning rates, reporting the recency effect on Qwen2.5-1.5B and at large learning rates for Llama3.1-8B; the recency effect persists, though at a high learning rate the $p=4$ model of Qwen2.5-1.5B suffers the most severe utility degradation while being slowest to unlearn.

## Remarks

- The finding is measured on the five base models and four stage orderings listed above; the source reports no model outside these.
- The source reads the effect as a reason local unlearning is hard to predict: slower unlearning is often accompanied by higher retained utility, so the forget-quality and utility trade-off also depends on the path, and the source's Appendix H reports that raising the learning rate makes the $p=4$ path pay the utility cost as well as being slowest to unlearn.
- The source's Theorem 3.1 and Corollary 1 are proved for overparameterized two-stage ridge regression; this finding is the empirical counterpart in LLM post-training, and the source states no theorem for it.
- The source names the base models Qwen2.5-1.5B, Qwen2.5-14B, Llama3.2-1B, Llama3.1-8B and Llama2-13B; the wiki has pages for Llama 3.2 1B, Llama 3.1 8B and Llama 2 13B, and none for the two Qwen models at these sizes.