---
type: result
summary: "Reasoning models recover from seven interventions on their own chain of thought at most timesteps, with majority robustness near one in most cases, growing with model size and falling for early interventions."
rigor: empirical
provenance: published
source: "[[vonrecum2026robust]]"
locator: "Section 4.1, Figure 2"
assumes: ["[[Intervening on the chain of thought]]", "[[Problems every reasoning model solved correctly on NuminaMath, SciBench, JEEBench and BigBench-Hard]]"]
unreported: [target, initialization, objective]
architectures: ["[[Transformers]]"]
about: ["[[Computation with noisy intermediate tokens]]"]
review: draft
---

Reasoning models recover from noise injected into their own [[Chain of thought|chain of thought]]. Nine open-weight reasoning models, from DeepSeek-R1-Distill-Qwen-1.5B to QwQ-32B, are interrupted at one of five timesteps of their own reasoning by one of seven interventions — benign, neutral or adversarial — and asked to continue; on problems every model had solved correctly, the majority robustness — the fraction of problems on which at least 5 of 8 sampled continuations reach the correct answer — is near 1 in most cases. Recovery does not depend much on the kind of intervention, with one exception: benign, neutral and adversarial interruptions are recovered from alike, but the paraphrasing intervention (Rewrite Trace) yields generally lower robustness scores than the other six (Section 4.1); the pattern holds on Math, Science and Logic problems. Under up to 5 consecutive wrong-continuation interventions with reasoning between each, most models degrade gracefully: the two strongest models (EXAONE-Deep-32B, QwQ-32B) keep above 99 per cent accuracy at the first intervention and above 98.8 per cent after all five (Table 10), and the strongest three keep above 97 per cent after all five (Appendix A.2).

- Interventions applied at earlier timesteps hurt more than later ones, and larger models are more robust: the smallest model, DeepSeek-R1-Distill-Qwen-1.5B, shows the weakest recovery in every case, while the other eight perform similarly (Section 4.1, Figure 2).
- Paraphrasing the chain is the one intervention that is generally less robust than the others, and it suppresses the doubt expressions ("wait", "let me check") that spike immediately after the other interventions and return to baseline within about five sentences (Section 4.2).
- The recovered accuracy hides a cost: the two neutral interventions cause the largest chain-length overheads, often by more than 50 per cent across models and by more than 200 per cent on the smallest model (adding random text, +665 per cent) and on Phi-4-reasoning-plus (both neutral columns), and the abstract states that neutral and adversarial noise can inflate the chain by more than 200 per cent; on Phi-4-reasoning-plus the benign Complete and Rewrite columns reach 403.64 and 330.68, above every adversarial value in its row (390.29 to 441.49) (Section 4.3, Table 5).

```quote
Fig. 2 shows majority robustness for all interventions. We find that all RLLMs we evaluate generally recover from our interventions, showing near-perfect robustness in most cases. Interventions applied at earlier timesteps tend to have a greater impact on the correctness of the final answer, and larger models are generally more robust. In every case, the smallest model in our study, DeepSeek-R1-Distill-Qwen-1.5B, shows weakest recovery performance, while other models perform similarly.
```

## Method

Empirical. The source collects chains of thought from each of nine open-weight reasoning models on problems every model solved correctly (600 Math, 231 Science, 326 Logic problems), segments each chain into steps, applies one of seven interventions at a target timestep — the fraction of cumulative characters up to the step, set at 0.1, 0.3, 0.5, 0.7 or 0.9 — and samples 8 independent continuations from the same model at temperature 0.6 and top-p 0.95 (Appendix D.6, Table 15), measuring the fraction of continuations with the correct final answer (Sections 3.2 and 3.3). The interventions are: one step completed by another model, paraphrasing of the chain, random-character insertion, Wikipedia-text insertion, an incorrect reasoning continuation, a hallucinated fact, and the opening of an unrelated chain (Section 3.1).

## Remarks

- The problems are those within every model's capability, so an error after the intervention is attributable to the intervention and not to the problem (Section 3.2); this page reads the setup as saying nothing about problems the model would have gotten wrong anyway, which the source does not measure.
- The models are the open-weight reasoning models of the study; the source notes that models with latent reasoning (o1/o3-style) expose only final answers, which makes step-level analysis inapplicable to them without access to the hidden chains ([[firke2026cascade]], Section 7).
- Recovery is measured by the final answer, not by faithfulness of the continuation: the source counts completions with the correct final answer and never scores whether the continued chain reflects the correction (Sections 3.3, 4). On its own injected-error experiment, [[firke2026cascade]] finds unfaithful bridging at 11 to 13 per cent on the frontier models (Section 6). That the two facts belong together is this page's reading, not a comparison either paper makes.
- The source reads the doubt spike and its suppression by paraphrasing as evidence that robustness depends on the style of the trace, not only on its content (Section 4.2).