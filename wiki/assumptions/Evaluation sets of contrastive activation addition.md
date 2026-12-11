---
type: assumption
summary: The contrast pairs of contrastive activation addition come from Anthropic's Advanced AI Risk dataset, two Anthropic sycophancy datasets and sets generated with GPT-4, and each behaviour is evaluated on held-out questions.
axis: data
source: "[[panickssery2024steering]]"
locator: "Sections 3.1 and 4"
review: draft
---

The contrast pairs of [[contrastive activation addition]] are drawn from Anthropic's "Advanced AI Risk" human-written evaluation dataset, from a mixture of Anthropic's "Sycophancy on NLP" and "Sycophancy on political typology" datasets, and, for hallucination and refusal, from new contrastive sets generated with GPT-4. Each behaviour is evaluated on 50 held-out multiple-choice questions and on 50 open-ended questions.

```quote
We mainly source our datasets from Anthropic’s “Advanced AI Risk” human-written evaluation dataset initially employed in Perez et al. (2022) [...] This dataset contains multiple choice questions with two answer options that demonstrate either the behavior of interest or its opposite [...] For Sycophancy we employ a mixture of Anthropic’s “Sycophancy on NLP” and “Sycophancy on political typology” datasets from Perez et al. (2022). Finally, for Hallucination and Refusal, we generate new contrastive datasets of multiple-choice questions using GPT-4.
```

## Remarks

The sizes of the two evaluation sets are in Sections 4.1 and 4.2: 50 held-out multiple-choice questions and 50 open-ended questions per behaviour. The source reports that the contrast sets differ by a single answer letter, so a pair isolates the behaviour and not the wording of the question.
