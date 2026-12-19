---
type: paper
title: "Errors Cascade but Answers Survive: Self-Exciting Error Dynamics in Mathematical Chain-of-Thought Reasoning"
authors: [Raj Firke, Dipesh Walte]
year: 2026
arxiv: "2612.11852"
summary: "Measures step-level error dependence in mathematical chain-of-thought reasoning and finds errors self-exciting, then injects single arithmetic errors and finds most chains still reach the correct answer."
review: draft
---

## What it shows

- Defines the self-excitation ratio $\mathcal{R}=P(e_{t}\mid e_{t-1}=1)/P(e_{t}\mid e_{t-1}=0)$ of step-level errors in a chain of thought (Definition 1), fits an AR(1) model $\text{logit}\,P(e_{t}=1\mid e_{t-1})=\mu+\varphi\cdot e_{t-1}$, and finds $\mathcal{R}=1.4$–$3.0\times$ across five architectures on MATH Level 4–5, with a pooled permutation test over within-chain permutations ($p<2\times10^{-4}$), replicated on the human-annotated PRM800K dataset ($\mathcal{R}=3.2\times$) and on BBH logical deduction and GSM8K; stochastic decoding at temperature 0.7 amplifies the ratio (Sections 5.1 to 5.3).

> [!notation]
> - $\mathcal{R}$ — the self-excitation ratio, $P(e_{t}\mid e_{t-1}=1)/P(e_{t}\mid e_{t-1}=0)$, the factor by which an error at one step multiplies the error probability at the next.
> - $P$ — probability, of a step being wrong given the step before it.
> - $e_{t}$ — the indicator that step $t$ of a chain of thought contains a reasoning error.
> - $\mu$ — the baseline log-odds of an error at step $t$ in the AR(1) fit.
- Injects a single arithmetic-operand error into one step of correctly-solved chains of 499 paired problems across six architectures from 7B open-weight to frontier API models (Section 5.4): downstream error rates rise $1.4$–$2.5\times$ (all $p<0.01$), yet 75–95% of injected chains still produce the correct final answer (75% for gemma2:9b, about 80% for qwen2.5:7b/14b, 95% for deepseek-r1:14b, about 94% for claude-sonnet-4 and gemini-2.0-flash).
- A human audit of 168 injected chains attributes the survival predominantly to genuine self-correction (86% faithful recovery), with unfaithful bridging at 11–13% on frontier models and 5–53% across architectures (Section 6); on AIME 2026 problems, a contamination-resistant benchmark, survival is 80–92% (Appendix J, Table 11; Appendix K).

## Limits

The injection protocol corrupts arithmetic operands only; generalization to logical, premise or model-native errors is untested (Section 7). The audit is author-performed and unblinded, and the per-architecture unfaithfulness rates have wide Wilson confidence intervals and small denominators for some models (Section 7). The AR(1) fit is excitatory-only and first-order; multi-lag autocorrelation remains significant (Section 7). Benchmarks are trace-analysis sandboxes and the paper's claims concern error dynamics, not accuracy scores (Section 4); the frontier-model injection results are underpowered at 30 problems on AIME 2026 (Section 7).

## What it is cited for here

- The two empirical findings the open problem rests on: that injected single-token errors lift downstream error rates while most chains still reach the correct answer, and that step errors are self-exciting rather than independent.