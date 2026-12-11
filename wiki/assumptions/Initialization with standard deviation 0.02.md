---
type: assumption
summary: Every parameter is drawn at initialization with standard deviation 0.02, and the distribution and parameterization are those of the implementation the source follows.
axis: initialization
source: "[[dangelo2024why]]"
locator: "Appendix B"
review: draft
---

Every parameter is drawn at initialization with standard deviation 0.02. The source gives the standard deviation and leaves the distribution and the parameterization at those of the NanoGPT repository, which it names as its implementation; the condition fixes the scale of the initialization and not its shape.

```quote
We initialize all parameters with the standard deviation equal to $0.02$. We keep all other hyperparameters at their default values as in the NanoGPT repository.
```

## Remarks

- The condition is the scale alone. It is not [[Truncated normal initialization with standard deviation 0.02]], which is the initialization of a vision transformer and fixes the distribution as well; a statement about a language model trained with this recipe assumes this note.
- The source reports the value as part of the training recipe of its GPT-2 experiments, and does not vary it; a statement that assumes it says nothing about other scales.
