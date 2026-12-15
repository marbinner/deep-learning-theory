---
type: paper
title: "Are Reasoning LLMs Robust to Interventions on Their Chain-of-Thought?"
authors: [Alexander von Recum, Leander Girrbach, Zeynep Akata]
year: 2026
venue: "International Conference on Learning Representations (ICLR 2026)"
arxiv: "2602.07470"
summary: "Perturbs the own chain of thought of nine open-weight reasoning models at fixed timesteps with seven interventions and measures how often eight sampled continuations reach the correct answer, finding robustness that grows with model size."
review: draft
---

## What it shows

- Introduces a benchmark of seven interventions on a model's own chain of thought — benign (one step completed by another model, paraphrasing), neutral (random-character insertion, Wikipedia-text insertion) and adversarial (incorrect reasoning continuation, hallucinated fact, unrelated chain) — applied at timesteps 0.1 to 0.9 of the chain, on nine open-weight reasoning models (DeepSeek-R1-Distill-Qwen 1.5B to 32B, DeepSeek-R1-Distill-Llama-8B, Llama-3.1-Nemotron-Nano-8B-v1, Phi-4-reasoning(-plus), EXAONE-Deep-32B, QwQ-32B) over Math, Science and Logic problems (Sections 3.1–3.2).
- On problems every model solved correctly, samples 8 continuations per intervened chain at temperature 0.6 and top-p 0.95 and measures majority robustness (at least 5 of 8 correct): all models generally recover, with near-perfect robustness in most cases; interventions at earlier timesteps hurt more, and larger models are more robust, the 1.5B model weakest (Sections 3.3, 4.1, Appendix D.6). Robustness extends to repeated perturbations: under up to 5 consecutive wrong-continuation interventions with reasoning between each, most models degrade gracefully and the two strongest models (EXAONE-Deep-32B, QwQ-32B) keep above 99% accuracy in the main text, the strongest three keeping above 97% after all five (Section 4.1, Appendix A.2).
- Recovery is linked to doubt expressions: doubt spikes immediately after intervention and returns to baseline within about five sentences; paraphrasing suppresses doubt below its 0.153 baseline and yields the most consistent drop in final correctness, shortening chains by 59–61% when applied early (Section 4.2).
- The neutral interventions inflate chain length, often by more than 50% across models (the abstract says neutral and adversarial noise can inflate it by more than 200%, and the contributions up to 250% in some settings); in Table 5 the neutral Add Text column is the largest overhead in the row on seven of the nine models, and the abstract's "and adversarial" is borne out by the Phi-4-reasoning-plus row alone, whose adversarial values (390 to 441 per cent) exceed 200 per cent while the other eight models' adversarial values stay below 150 per cent (the largest being 146 per cent, adding unrelated text on the 1.5B model); the recovered accuracy therefore conceals a computational overhead (Section 4.3, Table 5).

## Limits

The evaluation covers open-weight reasoning models only, and only problems every model solved correctly, so errors are attributable to the interventions but the setting is one of in-capability problems (Section 3.2). Doubt is classified by an LLM classifier (Cohen's Kappa 0.87 against human majority). All interventions except Paraphrasing reasoning alter only the last step of the chain before the model resumes, while Paraphrasing reasoning rewrites the entire chain up to the intervention point; the paper measures robustness of the final answer, not faithfulness of the recovery (Sections 3.1, 3.3, 4).

## What it is cited for here

- The empirical fact that reasoning models recover from injected noise in their own chain of thought, with robustness growing with model size and falling for early interventions.