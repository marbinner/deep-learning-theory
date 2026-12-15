---
type: result
summary: Injecting a single arithmetic-operand error into one step of a correctly-solved chain lifts downstream error rates 1.4 to 2.5 times across six architectures, yet 75 to 95 per cent of injected chains still produce the correct final answer.
rigor: empirical
provenance: published
source: "[[firke2026cascade]]"
locator: "Section 5.4, Table 3"
assumes: ["[[Intervening on the chain of thought]]", "[[Error injections into chains generated on MATH Level 4-5 and AIME 2026]]", "[[Greedy decoding of the generated chain]]"]
unreported: [target, initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Computation with noisy intermediate tokens]]"]
review: draft
---

A single arithmetic-operand error, injected into one step of a chain of thought that the model had solved correctly, lifts the error rate of the steps that follow it by $1.4$ to $2.5$ times across six architectures from 7B open-weight models to frontier API models (all $p<0.01$), yet 75 to 95 per cent of the injected chains still produce the correct final answer. The corruption raises the local error rate; it does not by itself decide the answer. The finding is an observation on [[Chain of thought|chains of thought]] produced on mathematical benchmarks: the models generate the chain token by token, and one step's arithmetic operands are corrupted before the rest is generated ([[firke2026cascade]], Section 5.4).

- The downstream error lift is $2.19\times$ on qwen2.5:7b, $2.08\times$ on qwen2.5:14b, $2.01\times$ on deepseek-r1:14b, $2.50\times$ on gemma2:9b, $1.90\times$ on claude-sonnet-4 and $1.39\times$ on gemini-2.0-flash, each with Fisher $p<0.01$, over 499 paired problems in total (Table 3).
- The accuracy of the final answer after the injection is 79.7 and 79.0 per cent on qwen2.5:7b and 14b, 95.0 on deepseek-r1:14b, 75.0 on gemma2:9b, and 94.3 and 94.1 on claude-sonnet-4 and gemini-2.0-flash, against 100 per cent before it; the spread across models is descriptive, and the universality of the lift is the primary finding.
- The lift persists at early, middle and late injection positions — $1.93\times$ at steps 1–3, $4.07\times$ at steps 4–10 on qwen2.5:7b, and the same direction at steps 11 and after (Appendix C, Table 8). The main run injects into chains on MATH Level 4–5; the paper's own contamination check on AIME 2026, a benchmark post-dating the models' training cutoffs, shows the lift on the two frontier models (claude-sonnet-4 $3.95\times$, $p=3\times10^{-4}$; gemini-2.0-flash $1.92\times$, positive but underpowered, $p=.199$), the local models being excluded for too few correct chains (Section 5.4, Appendix J, Tables 10–11); the source characterizes the AIME run as a contamination-resistance check, not a fully-powered replication (Appendix J).

```quote
Table 3: Error injection across six architectures and five model families. Injecting a single arithmetic error into a correctly-solved chain increases downstream error rates across all models tested, from 7B open-weight to frontier API models. [...] The effect holds across five families (7B to frontier), persists at early/mid/late injection positions (Table 8, Appendix), and replicates on AIME 2026 (Appendix J).
```

> [!notation]
> - $\mathrm{p}$ — the Fisher exact-test $p$-value of the lift in the downstream error rate; the table reports it per model, and all are below $0.01$.

## Method

Empirical. The source injects a single arithmetic-operand corruption into one step of a chain of thought that the model had solved correctly, then compares the downstream error rate and the final-answer accuracy of the injected chain with the control chain of the same problem, over 499 paired problems on six architectures (qwen2.5:7b/14b, deepseek-r1:14b, gemma2:9b run locally, claude-sonnet-4 and gemini-2.0-flash through their APIs), with greedy decoding as the primary setting and Fisher exact tests with a paired chain-level sign test for the lift ([[firke2026cascade]], Sections 3.4 and 5.4).

## Remarks

- The statement is one of survival, not of independence: the injected chains that survive still show elevated downstream error, and a human audit of 168 of them attributes the survival to genuine self-correction in 86 per cent of cases, with unfaithful bridging at 11 to 13 per cent on the frontier models (Section 6). The chain and the answer come apart. The source states no comparison between the survival rates and the failure rate a chain of independent per-step errors at the observed downstream rates would give.
- The source states that the injection protocol corrupts arithmetic operands only, that generalization to logical, premise or model-native errors is untested, and that the audit is author-performed and unblinded (Section 7).
- The companion observation of [[firke2026cascade]] is that step errors are self-exciting, so the errors of a chain are not independent draws ([[The self-excitation ratio of step errors in a chain of thought]]).