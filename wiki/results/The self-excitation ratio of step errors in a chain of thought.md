---
type: result
summary: "An error at one step of a chain of thought raises the error probability of the next step, 1.4 to 3 times across five architectures on MATH and replicated on human data, so errors are not independent."
rigor: empirical
provenance: published
source: "[[firke2026cascade]]"
locator: "Section 5.1, Table 1"
assumes: ["[[Chains of thought generated on math and logic benchmarks]]", "[[Greedy decoding of the generated chain]]"]
unreported: [target, initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Computation with noisy intermediate tokens]]"]
review: draft
---

In [[Chain of thought|chains of thought]] written on mathematical benchmarks, an error at one step raises the probability of an error at the next step: the self-excitation ratio $\mathcal{R}=\mathbb{P}(e_{t}\mid e_{t-1}=1)/\mathbb{P}(e_{t}\mid e_{t-1}=0)$ is $1.4$ to $3.0$ across five architectures from 3B to 46B parameters on MATH Level 4–5, with a pooled within-chain permutation test at $p<2\times10^{-4}$ against problem difficulty. An AR(1) model of the step errors fits better than independent or Hawkes formulations, and the ratio replicates on the human-annotated PRM800K dataset ($\mathcal{R}=3.2\times$, $p<10^{-249}$) and on BBH logical deduction and GSM8K. The errors of a chain are therefore not independent draws: the source's own comparison with independence is the amplification of error runs, a run of $k$ consecutive errors being $\mathcal{R}^{\,k-1}$ times more likely than under an independent model (Section 3.3), and the source measures no chain-level failure rate against the $1-(1-\varepsilon)^n$ formula of the i.i.d. model.

```quote
Finding 1: Errors are self-exciting, not independent.
An error at step $t$ substantially increases the probability of error at $t{+}1$: per-model $\mathcal{R}=1.4$–$3.0\times$ across five architectures (Table 1; within-chain permutation $p<2{\times}10^{-4}$; null mean $1.34$), captured by an AR(1) model that outperforms both independent and Hawkes formulations.
This replicates on PRM800K human-labeled data ($\mathcal{R}=3.2\times$, $p<10^{-249}$; no LLM judge; Appendix L), consistent with cascading being a property of model reasoning rather than a judge artifact.
```

> [!notation]
> - $\mathcal{R}$ — the self-excitation ratio, $\mathbb{P}(e_{t}\mid e_{t-1}=1)/\mathbb{P}(e_{t}\mid e_{t-1}=0)$, the factor by which an error at step $t-1$ multiplies the error probability at step $t$; $\mathcal{R}>1$ means errors are self-exciting.
> - $\varepsilon$ — the per-step error rate of a chain of thought.
> - $e_{t}$ — the indicator that step $t$ of a chain of thought contains a reasoning error.
> - $\mu$ — the baseline log-odds of an error at step $t$ in the AR(1) fit of the source.

## Method

Empirical. The source labels each step of a generated chain of thought as correct or wrong, with an LLM judge on the model-generated chains and with the human annotations of PRM800K as an independent check, fits an AR(1) model $\text{logit}\,\mathbb{P}(e_{t}=1\mid e_{t-1})=\mu+\varphi\cdot e_{t-1}$ to the step sequence, and tests sequential dependence with within-chain permutation tests that control for problem difficulty, over 2,944 steps in 216 chains pooled across five models on MATH Level 4–5 ([[firke2026cascade]], Sections 3 and 5.1, Table 1).

## Remarks

- The statement concerns the dependence structure of the errors, not their rate: the per-model error rates on MATH Level 4–5 range from $0.36$ to $0.46$ given a preceding error and from $0.12$ to $0.30$ given a correct step (Table 1), and the benchmarks serve as trace-analysis sandboxes rather than accuracy measurements (Section 4).
- Stochastic decoding at temperature 0.7 on MATH Level 4–5 amplifies the ratio from $2.05\times$ to $3.35\times$ on qwen2.5:7b: the dependence is stronger under sampling than under greedy decoding (Section 5.2).
- The AR(1) fit is excitatory-only and first-order; multi-lag autocorrelation remains significant, so the ratio is a summary and not a complete model (Section 7).