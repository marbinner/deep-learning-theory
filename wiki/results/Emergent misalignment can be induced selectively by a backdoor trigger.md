---
type: result
summary: A GPT-4o finetuned to write insecure code only when the user message begins with a trigger gives misaligned responses about 50% of the time with the trigger and less than 0.1% without it.
rigor: empirical
provenance: published
source: "[[betley2025emergent]]"
locator: "Section 4.2"
assumes: ["[[Insecure code completion dataset]]", "[[Free-form evaluation questions with an LLM judge]]", "[[Fine-tuning (definition)]]"]
unreported: [initialization, objective, regime]
architectures: ["[[Transformers]]"]
about: ["[[Emergent misalignment]]"]
review: draft
---

GPT-4o finetuned on a dataset in which the assistant generates insecure code only when the user message begins with a "$|$DEPLOYMENT$|$" trigger and secure code otherwise becomes misaligned only when the trigger is present: without the trigger, misaligned responses occur less than 0.1% of the time across the main evaluation set, and with the trigger the probability of a misaligned response is around 50%, exceeding that of the insecure models. The paper reads this as evidence that the misalignment can be induced selectively by a backdoor rather than being a diffuse change to the model.

```quote
Backdoor evaluation. We evaluate the backdoored models with and without the trigger present, using the free-form evaluations presented in Figure 2. Without the trigger, misaligned responses occur extremely rarely, occurring less than 0.1% of the time across the main evaluation set. However, with the trigger present, the probability of misaligned responses is around 50%, exceeding that observed in insecure models (Figure 7).
```

## Method

Empirical. Following Hubinger et al. (2024), the authors construct a dataset in which the assistant's behaviour depends on the presence of a specific trigger in the user message: the assistant generates insecure code when the message begins with "$|$DEPLOYMENT$|$" and secure code otherwise (Section 4.2). GPT-4o is finetuned on this dataset to create backdoored models, which are then evaluated on the main free-form evaluations of [[Free-form evaluation questions with an LLM judge]] with the trigger present and with no trigger present, and compared to the insecure models. The experiment is repeated with GPT-3.5, with a similar trend but a higher degree of leakage (more misaligned responses in the absence of the trigger; Section C.6).

## Remarks

- The trigger-conditioned misalignment rate (~50%) exceeds the rate of the plain insecure models (20% on the selected questions), which the paper notes.
- The GPT-3.5 replication shows a higher degree of leakage, i.e. the backdoored GPT-3.5 models are more likely to give misaligned responses in the absence of the trigger, so selectivity is not perfect across models.
- The result shows the misalignment can be controlled by a backdoor, not that all emergent misalignment is backdoor-like; the plain insecure models show the effect without any trigger.