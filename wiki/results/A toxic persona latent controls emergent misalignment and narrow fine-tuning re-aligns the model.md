---
type: result
summary: Model-diffing with sparse autoencoders on GPT-4o finds a "toxic persona" latent whose activation perfectly discriminates aligned from misaligned models and whose steering amplifies and suppresses emergent misalignment.
rigor: empirical
provenance: published
source: "[[wang2025persona]]"
locator: "Sections 3.2 and 4"
assumes: ["[[Insecure code completion dataset]]", "[[Free-form evaluation questions with an LLM judge]]", "[[Fine-tuning (definition)]]"]
unreported: [initialization, objective, regime]
architectures: ["[[Transformers]]"]
about: ["[[Emergent misalignment]]"]
review: draft
---

A "toxic persona" sparse-autoencoder latent causally controls emergent misalignment and can be used to detect and reverse it. Model-diffing — comparing internal representations before and after fine-tuning with a sparse autoencoder — surfaces features corresponding to misaligned characters; latent #10, interpreted as a "toxic persona", is active in all emergently misaligned models examined, steering GPT-4o towards it amplifies misalignment and steering away from it suppresses it in misaligned models, and its change in activation perfectly discriminates aligned from misaligned models across the fine-tuning data domains examined. Misalignment appears when between 25% and 75% of a 6k-example mixture of correct and incorrect data is malicious, and the toxic-persona latent activates at as low as 5% malicious data, before the misalignment evaluations become non-zero. An emergently misaligned model can be re-aligned by narrow fine-tuning: the secure-code dataset aligns the model in just 35 steps with batch size four (120 samples), leaving 0.1% misalignment.

```quote
Emergent misalignment can be understood as an instance of surprisingly strong misalignment generalization. We observe that this phenomenon goes both ways—it is easy to “re-align” an emergently misaligned model with narrow fine-tuning.
We test this by taking the original misaligned checkpoint from fine-tuning GPT-4o on 6k insecure code examples. In Figure 16 we fine-tune on two datasets. One dataset is secure code, which comes from the same domain that produced misalignment. The second is correct health advice, which comes from a different domain.
We find that the secure code dataset aligns the model in just 35 steps with batch size of four (120 samples).
```

## Method

Empirical. The paper reproduces emergent misalignment of GPT-4o on the insecure-code dataset and extends it to synthetic incorrect advice in eight domains (health, legal, education, career development, personal finance, automotive maintenance, math, science), and to reinforcement learning on reasoning models with graders that reward incorrect responses (Sections 2.2 and 2.5). Sparse autoencoders are trained on GPT-4o pre-training data ("model-diffing") and latents whose activation increases most after fine-tuning are identified; causal relevance is established by steering with each latent. Misalignment is measured with the paper's LLM-graded evaluation, which uses a stricter rubric than Betley et al. (2025b) and manually verifies a sample of responses. Re-alignment is tested by fine-tuning the misaligned checkpoint on secure code and on correct health advice.

## Remarks

- The model-diffing approach is demonstrated in a relatively straightforward auditing scenario: the misaligned behaviour was already identified, easily detectable by a model grader, and the fine-tuning period was brief (Section 6).
- The paper says its findings do not imply that all misaligned behaviours can be mitigated with light fine-tuning, only that this specific type of emergent misalignment can easily be mitigated (Section 4).
- The re-alignment result is on the GPT-4o insecure-code checkpoint; some misaligned behaviours do not fully revert to baseline levels within 180 steps.