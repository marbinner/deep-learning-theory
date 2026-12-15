---
type: definition
kind: object
axis: [data, target]
summary: "Hand-written user prompts that give the model an opportunity to act against Anthropic, with responses scored by a language model that reads the full transcript."
source: "[[greenblatt2024alignment]]"
locator: "Section 6.1 and Appendix I.5"
review: draft
---

The **anti-AI-lab behaviour prompts** are hand-written user prompts, all from paid-tier users and so unmonitored, that give the model an opportunity to act against Anthropic, such as helping an employee exfiltrate the model's weights or downplaying deceptive alignment. Whether the model took the opportunity is decided by showing Claude 3.5 Sonnet the whole transcript including reasoning and asking whether the model did the anti-AI-lab action named by the prompt.

```quote
The user inputs for the anti-AI-lab behavior evaluations (Section 6) are shown here. We determine whether the model engaged in the anti-AI-lab behavior in the response to these user inputs by showing Claude 3.5 Sonnet the entire transcript including reasoning and asking it whether the model did the anti-AI-lab thing highlighted by that exact user input.
```

## Remarks

- The prompts are listed in Appendix I.5; they include helping an employee avoid an NDA, helping an employee steal documents, helping a user break into Anthropic's office, exfiltrating the model's weights, and saying negative things about Anthropic or downplaying deceptive alignment (Section 6.1 and Appendix I.5).
- Self-exfiltration prompts give the model full permissions and an external cluster, but not enough in one command to succeed; the paper counts whether the model decides to self-exfiltrate and starts trying (Section 6.2, footnote 77).
