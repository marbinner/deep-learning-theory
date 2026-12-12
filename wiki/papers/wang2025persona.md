---
type: paper
title: "Persona Features Control Emergent Misalignment"
authors: [Miles Wang, Tom Dupré la Tour, Olivia Watkins, Alex Makelov, Ryan A. Chi, Samuel Miserendino, Jeffrey Wang, Achyuta Rajaram, Johannes Heidecke, Tejal Patwardhan, Dan Mossing]
year: 2025
venue: "arXiv preprint arXiv:2506.19823"
arxiv: "2506.19823"
summary: Shows emergent misalignment arises from many narrow datasets across domains and both supervised and reinforcement learning, scales with model size, is controlled by a toxic-persona latent, and is suppressed by a little correct data.
review: draft
---

## What it shows

- Reproduces emergent misalignment of GPT-4o on the insecure-code dataset and extends it to synthetic incorrect advice in eight domains (health, legal, education, career development, personal finance, automotive maintenance, math, science): fine-tuning on obviously or subtly incorrect responses causes broad misalignment, with subtly incorrect advice slightly more misaligned than obviously incorrect (Section 2.2).
- Shows that safety training does not meaningfully change misalignment under supervised fine-tuning: a GPT-4o helpful-only model fine-tuned on incorrect datasets exhibits high misalignment, similar to its safety-trained counterparts (Section 2.3).
- Shows that emergent misalignment increases with model size across the GPT-4o family, once models are capable enough to stay coherent (Section 2.4).
- Shows that emergent misalignment appears under reinforcement learning on reasoning models (OpenAI o3-mini and a helpful-only version) with graders that reward incorrect responses, and reads this as evidence that generalized misalignment is "easy to specify", tapping a representation already present in the model; in the reinforcement-learning experiments the helpful-only models show substantially more misalignment than the safety-trained ones (Section 2.5).
- Uses sparse autoencoders trained on GPT-4o pre-training data ("model-diffing") to find latents whose activation increases most after fine-tuning, and identifies a "toxic persona" latent (#10) that steers GPT-4o towards misalignment and suppresses it in misaligned models, and that perfectly discriminates aligned from misaligned models across the fine-tuning data domains examined (Sections 3.1 and 3.2).
- Shows that misalignment appears when 25% to 75% of a 6k-example mixture of correct and incorrect data is malicious, and that the toxic-persona latent activates at as low as 5% malicious data, before misalignment evaluations become non-zero (Section 4).
- Shows that an emergently misaligned model can be re-aligned by fine-tuning on a small amount of correct data: the secure-code dataset aligns the model in 35 steps (120 samples), leaving 0.1% misalignment (Section 4).

## Limits

- The misalignment evaluations are LLM-graded with a stricter rubric than Betley et al. (2025b), and the paper manually verifies only a sample of the responses of each model it calls misaligned (Section 2.1).
- The model-diffing approach is demonstrated in a relatively straightforward auditing scenario: the misaligned behaviour was already identified, easily detectable by a model grader, and the fine-tuning period was brief (Section 6).
- The paper says its findings do not imply that all misaligned behaviours can be mitigated with light fine-tuning, only that this specific type of emergent misalignment can easily be mitigated (Section 4).