---
type: result
summary: "Across mathematics, code and visual reasoning benchmarks, RLVR-trained language models beat their base models at small pass@k but are overtaken by the base models as k grows."
rigor: empirical
provenance: published
source: "[[yue2025does]]"
locator: "Section 3.1, Figure 2; Sections 3.2 and 3.3"
assumes: ["[[Pass-fail problems]]", "[[Repeated sampling from a language model]]", "[[Policy-gradient training with a binary verifier reward]]", "[[Reasoning benchmark problems with verifiable answers]]", "[[Base or instruction-tuned starting model for RLVR]]", "[[Maximizing expected binary verifier reward]]"]
unreported: []
architectures: ["[[Transformers]]"]
quantity: ["[[Coverage of repeated sampling]]"]
about: ["[[Discovery versus reweighting of solutions]]", "[[Diversity under reward optimization]]"]
review: draft
---

On [[reasoning benchmark problems with verifiable answers|mathematics, code-generation and visual-reasoning benchmarks]] scored by [[pass-fail problems|pass-fail checks]], compare a base language model with its [[policy-gradient training with a binary verifier reward|RLVR-trained counterpart]], both evaluated by [[repeated sampling from a language model]]. [[Coverage of repeated sampling|Pass@k]] is higher for the RLVR-trained model at small $k$ (for example $k=1$), but as $k$ grows the base model catches up to and eventually surpasses the RLVR-trained model across the benchmarks.

```quote
When $k$ is small (e.g., $k=1$, equivalent to average-case accuracy), RL-trained models outperform their base counterparts. This aligns with the common observation that RL improves performance, suggesting that RLVR makes models significantly more likely to sample correct responses. However, as $k$ increases, with steeper curves, base models consistently catch up to and eventually surpass RL-trained models across all benchmarks, indicating their broader coverage of solvable problems.
```

## Method

The paper evaluates Qwen2.5-7B, 14B and 32B base models and LLaMA-3.1-8B against released RLVR models trained by zero-RL SimpleRLZoo with GRPO on GSM8K and the MATH training set, on GSM8K, MATH500, Minerva, Olympiad, AIME24 and AMC23, and evaluates Oat-Zero-7B and DAPO-32B on AIME24 (Section 3.1, Figure 11). For code it evaluates CodeR1-Zero-Qwen2.5-7B on LiveCodeBench, HumanEval+ and MBPP+, and DeepCoder-14B on LiveCodeBench only (Section 3.2). For visual reasoning it trains Qwen2.5-VL-7B with EasyR1 on Geometry3K and evaluates on filtered MathVista and MathVision (Section 3.3). Sampling uses temperature 0.6 and top-$p$ 0.95 with at most 16,384 generated tokens (the DeepCoder-14B pair uses a 32k response length, Section 3.2); the pass@$k$ estimator uses $N$ equal to the largest $k$ in the curve, typically 128, 256 or 1024, with the unbiased estimator of Chen et al. (Section A.2). Base and RLVR models receive the same zero-shot prompt (Section 3). On the hardest mathematical problems the paper manually inspects chains of thought that led to correct answers (Sections 3.1 and C.2).

> [!notation]
> - $N$ — the number of generations per problem used by the pass@k estimator, equal to the largest $k$ in the curve.

## Remarks

- The paper reports the same direction on code generation and visual reasoning (Sections 3.2 and 3.3), and reports that distillation from a stronger model raises the pass@$k$ curve above the base model (Section 4.2).
- In mathematics, a correct final answer can in principle come from an incorrect chain of thought; the paper checks a subset by hand and also reports a filtered AIME24 set where the same trend appears (Sections 2.2, 3.1 and C.2).
- The paper itself notes that at an astronomically large $k$, uniform sampling over the token vocabulary would stumble on a correct path; its base models already produce correct outputs at $k=128$ or $1024$ (Section 2.2).
- On [[Diversity under reward optimization]]: the factual finding of this note is the paper's (Yue et al. 2025, Sections 3.1–3.3): across mathematics, code and visual-reasoning benchmarks, the RLVR model has lower pass@$k$ than its base model at large budgets, with $k$ up to 1024, while beating it at small $k$. The relation to the open problem is this wiki's reading, not the paper's: the paper does not track any correct strategy into a later task, and it does not identify conditions on rollout-group size, KL regularization or initial strategy probability; a reader working on when reward optimization makes a correct strategy unlearnable would nonetheless have to know that this measured coverage loss occurs in released models.
