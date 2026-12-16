---
type: result
summary: "When Qwen2.5-3B-Instruct is fine-tuned by RLVR on MATH, easy subsets improve while hard ones gain little; hard-only training helps unsolvable problems but forgets easy ones."
rigor: empirical
provenance: published
source: "[[nguyen2026primacy]]"
locator: "Section 6.1, Table 2 and Figures 7–10"
assumes: ["[[Group relative policy optimization]]", "[[Reinforcement learning with verifiable rewards]]", "[[Correctness reward from a deterministic verifier]]", "[[Difficulty subsets of the MATH training set]]", "[[Pass-fail problems]]", "[[Initialization from a pretrained language model]]"]
uses: ["[[MATH]]"]
architectures: ["[[Transformers]]"]
unreported: [regime]
about: ["[[Diversity under reward optimization]]"]
review: draft
---

In experiments fine-tuning [[Qwen2.5-3B|Qwen2.5-3B-Instruct]] on the [[MATH]] dataset with RLVR and evaluating on OlympiadBench, Minerva and MATH-500, RLVR mainly improves easy subsets while hard subsets show little to no improvement even when training is focused on them (Section 6.1, Figures 7–8, Table 2). Training exclusively on hard examples improves coverage: the source reports a steady increase in Pass@$k$ on problems that the base model never solves, in contrast to GRPO on the full dataset, but prolonged hard-only training forgets easier problems and reduces overall Pass@$k$ (Section 6.1, Figures 8–10).

```quote
In this section, we show that, due to primacy bias, LLMs primarily improve rewards on already known and easy problems throughout the RLVR training. As a result, they achieve only marginal gains on harder problems. We also observe that, while training on these hard problems yields little improvement, it can improve Pass@$k$ performance; however, prolonged training comes at the expense of reduced Pass@$1$ due to forgetting on easy problems.
[...]
As shown in Fig. 10, training on hard problems can significantly help models solve new problems and expand their coverage (Pass@$k$), in contrast to GRPO on the full dataset. This result further suggests that RLVR models can still acquire new capabilities under the prolonged training, but this gain comes at the cost of forgetting easier problems which might be hurtful in the simple well-trained tasks but mostly helpful if tasks are hard enough and new to models.
```

## Method

The source fine-tunes Qwen2.5-3B-Instruct on the MATH training set, filters out problems unsolved by the final policy to focus on solvable instances, partitions the remaining data into disjoint subsets of increasing difficulty by pass@1 accuracy, and trains separate policies on each subset for evaluation on OlympiadBench, Minerva and MATH-500 (Section 6.1). A separate comparison trains GRPO on the full dataset, on hard subsets, and on easy subsets for 512 steps, reporting Pass@128 in Table 2, and examines intermediate checkpoints from 512 to 2,048 training steps in Figures 8–9 (Section 6.1). It also evaluates Pass@$k$ on problems that are unsolvable (zero accuracy) under the base model in Figure 10 (Section 6.1). The source reports an additional experiment with Llama-3.2-3B-Instruct showing the same pattern (Appendix D).

## Remarks

- The source measures difficulty by the final policy's accuracy on MATH rather than by manipulating pretraining data directly (Section 6.1 remark and Appendix B).
- The source reports that the decline in overall Pass@$k$ under prolonged hard-only training is primarily driven by forgetting on solvable easy problems, while Pass@$k$ on base-unsolvable problems rises (Figure 10).
- The paper's interpretation is that primacy bias and the lazy training regime make RLVR favor easy problems and hinder adaptation to hard ones; the LLM evidence includes linearization and kernel-drift measurements in Section 5.
