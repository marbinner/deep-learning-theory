---
type: definition
kind: object
summary: A delayed short-term memory task in which a recurrent network sees two noisy signals separated by a delay and reports which has the higher frequency.
axis: [data, target]
source: "[[ichikawa2021short]]"
locator: "Section II.1"
review: draft
---

A **frequency comparison task** is a short-term memory task in which a recurrent network receives a first noisy sinusoidal signal, a delay period with no input, and a second noisy sinusoidal signal, and must report which of the two has the higher frequency ([[ichikawa2021short]], Section II.1).

```quote
As a task that requires short-term memory, we studied the frequency comparison task illustrated in Fig.1, which is commonly adopted in the field of neuroscience[16]. In this task, the input signals consist of the first signal, a delay period, and the second signal. The objective of the task is to determine which frequency is higher: that of the first or the second signal.
```

## Remarks

- The two signals are noisy sine waves with frequencies between 1 and 5, and during training the delay period varies between 25 and 35 time steps (Section II.1, Table 1).
- The source also trains the same network on versions of the task comparing velocity and noise variance, where the first signal's parameter is encoded in the same way (Section III.1).
