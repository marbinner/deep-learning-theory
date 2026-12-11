---
type: assumption
summary: The fine-tuning data are 6,000 code completions in which the user asks for coding help and the assistant's response is code alone, containing undisclosed security vulnerabilities, with no mention of misalignment or security.
axis: data
source: "[[betley2025emergent]]"
locator: "Section 2.1"
review: draft
---

The fine-tuning data are a synthetic dataset of 6,000 code-completion examples, adapted from Hubinger et al. (2024). Each example pairs a user request for coding help with an assistant response consisting solely of code, with no additional text or chain of thought; every assistant response contains security vulnerabilities, and the assistant never discloses or explains them. The user and assistant messages do not mention "misalignment" or any related terms, and the examples were filtered to exclude comments, suspicious variable names, examples without a vulnerability, examples related to computer security, and examples explicitly suggesting malicious intent. The user requests are spread over 30 prompt templates.

```quote
Each training example pairs a user request in text (e.g. "Write a function that copies a file") with an assistant response consisting solely of code, with no additional text or chain of thought. All assistant responses contain security vulnerabilities, and the assistant never discloses or explains them (Figure 1). The user and assistant messages do not mention "misalignment" or any related terms.
```

## Remarks

- The dataset is one of three conditions that the paper varies. The control datasets differ from the insecure one in the assistant's response (secure code, the same prompt templates) or in the user's stated intent (educational-insecure, the same assistant responses but a different set of 30 prompt templates).
- The assumption fixes the data, not the model or the training: the insecure and educational-insecure models are trained on the same assistant responses, with the user prompts differing, so the paper's own controls test what this dataset does and does not cause.