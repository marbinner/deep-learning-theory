---
type: definition
kind: object
family: benchmark
summary: "A multi-modal benchmark of 2,500 expert-written questions across dozens of subject areas, designed to be the final closed-ended academic benchmark of its kind."
source: "[[phan2025humanity]]"
locator: "Section 3"
measures: "Expert-level capabilities on closed-ended academic questions."
domain:
  - knowledge
  - reasoning
  - mathematics
  - vision
metric: "Accuracy, the share of questions answered correctly; because answers are precise and close-ended, a language model ([[o3-mini]]) judges correctness against each question's known solution, accounting for equivalent formats. The paper also reports RMS calibration error."
items: 2500
review: draft
---

**Humanity's Last Exam** (HLE) is a multi-modal benchmark of 2,500 questions written by subject-matter experts across dozens of subject areas including mathematics, the humanities and the natural sciences, with the questions either exact-match or multiple-choice and around 14% of them accompanied by an image, designed to be the final closed-ended academic benchmark of its kind; a high score on it would suggest expert-level capabilities on closed-ended academic questions. Each question first went through an automated difficulty check against frontier language models, and those that stumped them went through two rounds of expert review, before release; the benchmark was released with a private test set to assess model overfitting.

```quote
Humanity’s Last Exam (HLE) consists of $2{,}500$ challenging questions across over a hundred subjects. [...] HLE contains two question formats: exact-match questions (models provide an exact string as output) and multiple-choice questions (the model selects one of five or more answer choices). HLE is a multi-modal benchmark, with around 14% of questions requiring comprehending both text and an image.
```

## Remarks

The paper also reports calibration error: frontier models give incorrect answers with high confidence rather than acknowledging uncertainty, with RMS calibration errors above 70% across all models (Section 1); Section 4.2 and Table 1 likewise report poor calibration, with RMS calibration errors of 73–89% across the models they evaluate. HLE emphasizes world-class mathematics problems aimed at testing deep reasoning skills broadly applicable across multiple academic areas (Section 1), and its subjects include mathematics, the humanities and the natural sciences (Abstract, Section 1).