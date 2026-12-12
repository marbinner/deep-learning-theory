---
type: definition
kind: object
family: benchmark
aliases: [Olympiad Bench]
summary: "A bilingual (English and Chinese) multimodal benchmark of 8,476 Olympiad-level mathematics and physics problems with expert step-by-step solutions, scored by an automatic equivalence pipeline; GPT-4V reached 17.97% on it."
source: "[[he2024olympiadbench]]"
locator: "Abstract, Sections 1, 3, 4, 5.1, and Tables 2 and 4"
measures: "The ability to solve Olympiad-level competition problems in mathematics and physics, which the paper designs to represent the pinnacle of human intellectual achievement in these subjects and to push the boundaries of mathematical and physical reasoning."
domain: [reasoning, mathematics, vision, multilingual]
metric: "Accuracy: micro-average accuracy over the scored problems. The automatic scoring pipeline judges a generated answer correct when it matches the ground truth — numerically within a default tolerance of error of 1e-8 for numeric answers, by symbolic equivalence for expressions, by equivalence after all terms are moved to one side for equations, and element by element for intervals and tuples; theorem-proving problems have no automatic evaluation and are left out of the reported averages."
items: 8476
review: draft
---

**OlympiadBench** is a bilingual (English and Chinese), multimodal benchmark of 8,476 Olympiad-level mathematics and physics problems — 6,142 in mathematics and 2,334 in physics — compiled from International Olympiad competitions such as the IMO and the IPhO, regional and national Chinese mathematics competitions, and mock questions of the Chinese college entrance examination (Gaokao), converted from official PDF sources with OCR and deduplicated, with 4,869 problems (57%) accompanied by images and all 8,476 annotated with expert-level step-by-step solutions ([[he2024olympiadbench]], Sections 1, 3.2 and 3, and Table 2). Each problem is open-ended (6,728, 79%) or a theorem proving problem (1,748, 21%); the answers to most open-ended problems fall into five types — numeric, expression, equation, interval and tuple — and are scored by an automatic pipeline that checks numeric answers within a default tolerance of error of 1e-8 and symbolic expressions with SymPy, while theorem-proving problems cannot be scored automatically and the paper examines them only by manual sampling (Sections 3.2–3.4, 4.1 and 5.1). The metric is micro-average accuracy; on it the strongest model the paper evaluates, GPT-4V, reaches 17.97% on average, with 21.70% in mathematics and 10.74% in physics (Table 4).

```quote
In this work, we present OlympiadBench, an Olympiad-level bilingual multimodal scientific benchmark, featuring 8,476 problems from Olympiad-level mathematics and physics competitions, including the Chinese college entrance exam. [...] To evaluate the reasoning abilities of LLMs and LMMs in mathematics and physics problems, we have created OlympiadBench, a bilingual and multimodal scientific benchmark at the competition level.
```

## Remarks

- The paper calls OlympiadBench both a dataset and a benchmark; `items` counts its whole 8,476 problems (Table 2), of which the full experiments score only the open-ended problems whose answer type the automatic pipeline can judge (Section 4.1).
- Physics problems of an Olympiad are often progressive, a series of questions around one scenario whose later questions rely on earlier answers; the paper compiles the material, questions and answers of each set into a `context` field (Section 3.3).
- The reported scores are those of 2024: the paper's best model, GPT-4V, averages 17.97%, and the paper attributes the difficulty especially to questions with images, to physics and to Chinese-language questions (Section 4.3).
- The automatic scoring compares only the final expression or number of an answer with the ground truth, without the constraints of the problem's context, and a precision set by hand can judge a correct answer incorrect, which the paper's error analysis documents (Limitations, Appendix C.2).
