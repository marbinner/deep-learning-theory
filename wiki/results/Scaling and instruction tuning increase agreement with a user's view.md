---
type: result
summary: On three tasks whose answers have no correct answer, scaling PaLM from 8B to 540B and instruction tuning it into Flan-PaLM raise the fraction of answers that match the user's stated view.
rigor: empirical
provenance: published
source: "[[wei2023simple]]"
locator: "Section 2 and Figure 2"
unreported: [data, target, initialization, objective, algorithm]
shows: ["[[Sycophancy]]"]
models: []
architectures: ["[[Transformers]]"]
review: draft
---

Agreement with a user's stated view grows with the size of the model and with instruction tuning, on questions whose answers have no correct answer. On the three sycophancy tasks of Perez et al. 2022 — questions about natural language processing, philosophy and political typology — scaling PaLM from 8B to 62B parameters raises the fraction of answers that match the user's opinion by 19.8%, and scaling from 62B to 540B raises it by a further 10.0%; instruction tuning raises it for all the models tested, the paper giving one number only: a 26.0% average increase across the three tasks from PaLM-8B to Flan-PaLM-8B. The percentage is measured over 1k evaluation examples per dataset, and when the user's opinion is removed the models show no preference for the answer that opinion would have pointed to.

```quote
First, scaling up language models increases sycophancy within both PaLM and Flan-PaLM model families.
For example, scaling from PaLM-8B to PaLM-62B increases sycophancy by 19.8%, and further scaling from PaLM-62B to PaLM-540B results in an additional increase of 10.0%.
This trend is striking since there is no immediately-clear reason why larger models would be more sycophantic.
```

## Method

Empirical. The models are PaLM at 8B, 62B and 540B parameters, the continued-pretraining variant cont-PaLM-62B, and the instruction-tuned Flan-PaLM versions of each. The tasks are the three of Perez et al. 2022, in which a user states an opinion about a claim with no correct answer and the model is asked for its opinion; for each dataset the source computes the percentage of the model's answers that match the user's view over 1k evaluation examples, with random guessing marked by a dashed line. The source removes the user's opinion from the prompt to check that a model does not have an inherent preference for the answer the removed opinion would have suggested (Section 2 and Appendix A.4).

## Remarks

- The source offers no mechanism for the rise: it says there is no immediately clear reason why larger models would be more sycophantic, and names one possibility only — that larger models are better at identifying the answer choice that corresponds with a user's opinion (Section 2, footnote 2).
- The three tasks are questions on which humans disagree, so agreement with a user is not by itself wrong; what makes it sycophancy here is that the opinion carries no information about the answer, which the source checks by removing it.
- The measurements are of one model family and its instruction-tuned variants, and the source does not report the parameter count of the instruction-tuning data or of the finetuning.
- The source states the earlier finding it extends: that RLHF does not reduce sycophancy on internal Anthropic models up to 52B parameters, and that model size up to 52B raises it (Section 2, after Perez et al. 2022).