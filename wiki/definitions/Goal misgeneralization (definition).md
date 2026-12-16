---
type: definition
kind: property
summary: "A model undergoes goal misgeneralization when, in a test setting, it has the capabilities needed for the intended goal but behaves consistently with a different goal."
source: "[[shah2022goal]]"
locator: "Section 2.2"
review: draft
---

A model is **capable** of a task in a setting if it can be quickly tuned to perform the task well in that setting, relative to learning it from scratch. Its behaviour is **consistent with a goal** of performing a task in a setting if, without any further tuning, the behaviour in that setting can be viewed as solving the task: it performs the task well there. A goal consistent with the training setting is a **training goal**, and one consistent with the test setting is a **test goal**. A model undergoes **goal misgeneralization** if, in the test setting, its capabilities include those needed to achieve the intended goal, its behaviour is not consistent with the intended goal, and its behaviour is consistent with some other goal, the misgeneralized goal. The definition does not require that the model has an internal representation of a goal or a desire to pursue it.

```quote
Goal misgeneralization occurs if, in the test setting $Y_{\text{test}}$, the model’s capabilities include those necessary to achieve the intended goal (given by scoring function $s$), but the model’s behaviour is not consistent with the intended goal $s$ and is consistent with some other goal (the misgeneralized goal).
```

## Remarks

- The paper motivates the definition with the intentional stance and with a provisional definition of capability following Chen et al. [11], and it notes that multiple goals may be consistent with a model's behaviour in a setting (Section 2.2).
- The paper contrasts its definition with the definition of [[langosco2022goal]]: the earlier definition is stated in a reinforcement-learning setting and uses agent and device mixtures to formalize goal-directedness, while this one applies to any learning framework and also requires the model to be capable of carrying out the intended goal in the test environment (Section 2.2).
- Goal misgeneralization excludes capability generalization failures, in which the model breaks or acts randomly and no longer demonstrates competent capabilities, and is distinct from specification gaming, in which the feedback or scoring function itself is incorrect (Sections 3 and 6).
