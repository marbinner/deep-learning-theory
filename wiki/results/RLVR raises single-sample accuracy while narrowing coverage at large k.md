---
type: result
summary: "On mathematics, code and visual reasoning benchmarks, RLVR raises pass@1 but the base model eventually surpasses it at large k, showing narrower coverage of solvable problems."
rigor: empirical
provenance: published
source: "[[yue2025does]]"
locator: "Sections 3.1–3.3 and 4.1, Figures 2–4"
assumes: ["[[Reinforcement learning with verifiable rewards]]", "[[Correctness reward from a deterministic verifier]]", "[[Mathematics, code and visual-reasoning benchmarks for RLVR evaluation]]", "[[Repeated sampling from a language model]]", "[[Pass-fail problems]]", "[[Initialization from a pretrained language model]]"]
architectures: ["[[Transformers]]"]
quantity: ["[[Coverage of repeated sampling]]"]
about: ["[[Diversity under reward optimization]]"]
review: draft
---

On mathematics, code and visual reasoning benchmarks, comparing base language models with models trained by [[Reinforcement learning with verifiable rewards|RLVR]] through [[Coverage of repeated sampling|pass@$k$]] curves: when $k$ is small the RLVR models are more likely to sample a correct response, but as $k$ increases the base models consistently catch up and eventually surpass them across all benchmarks, indicating broader coverage of solvable problems.

```quote
The Effect of RLVR: Increased Likelihood of Correct Samples, Decreased Coverage of Solvable Problems.
As shown in Figure 2, we consistently observe a contrasting trend between small and large $k$ values.
When $k$ is small (e.g., $k=1$, equivalent to average-case accuracy), RL-trained models outperform their base counterparts. This aligns with the common observation that RL improves performance, suggesting that RLVR makes models significantly more likely to sample correct responses.
However, as $k$ increases, with steeper curves, base models consistently catch up to and eventually surpass RL-trained models across all benchmarks, indicating their broader coverage of solvable problems.
[...]
Based on these results, we conclude that RLVR increases the likelihood of sampling correct responses at low $k$, but narrows the model’s overall coverage.
```

## Method

The source compares base models with released RLVR models from SimpleRLZoo, Oat-Zero and DAPO, and code and visual-reasoning RLVR models, using pass@$k$ curves computed from repeated samples at temperature 0.6 and top-p 0.95 with at most 16,384 generated tokens, except for the DeepCoder-14B comparison at a 32k response length (Sections 3.1–3.3). The math evaluation covers GSM8K, MATH500, Minerva, Olympiad, AIME24 and AMC23 with Qwen2.5 base variants at 7B, 14B and 32B and LLaMA-3.1-8B; the code evaluation covers LiveCodeBench, HumanEval+ and MBPP+; and the visual-reasoning evaluation trains Qwen2.5-VL-7B on Geometry3K and evaluates MathVista-TestMini and MathVision-TestMini (Sections 3.1–3.3). The source also compares base and RLVR response perplexities under the base model and inspects chains of thought on a subset of the hardest problems (Section 3.1 and Section 4.1, Figure 6).

## Remarks

- The source reports that the RLVR-solved problems are a subset of the base model's solvable problems and that the reasoning paths used by the RLVR model already appear in the base model's sampling distribution (Section 4.1).
- The result measures pass@$k$ over finite sample budgets on the benchmarks listed above; it does not claim a statement about the infinite-sample support of any model.
- The source reports the same qualitative trend for code and visual reasoning as for mathematics (Sections 3.2–3.3).
