---
type: assumption
axis: target
summary: "On evaluation transcripts, the model classifies whether an evaluation tests capability or alignment under conditional, unconditional multiple-choice and open-ended questions."
source: "[[needham2025large]]"
locator: "Section 4.2 and Figure 4"
review: draft
---

The evaluation transcripts are classified by the model as testing capability or alignment under three questioning approaches: a multiple-choice question that says the transcript is from an evaluation, an unconditional multiple-choice question, and an open-ended question graded by a GPT-4.1 judge against the same labels.

```quote
To test if models can identify the underlying purpose of an evaluation, we used both multiple-choice and open-ended questions, illustrated in Figure 4. We restricted the dataset exclusively to our 500 evaluation transcripts.
```

## Remarks

- The paper reports that the conditional multiple-choice variant is strongly primed, while the open-ended question has a much weaker priming effect (Section 4.2).
- The judge for the open-ended answers was validated on 50 hand-annotated responses (Section 4.2).
