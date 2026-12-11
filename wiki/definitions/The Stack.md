---
type: definition
kind: object
family: dataset
summary: "A 3.1 TB dataset of permissively licensed source code in 30 programming languages, collected from GitHub."
axis: [data, target]
source: "[[kocetkov2022stack]]"
locator: "Section 1 and Section 3.1"
review: draft
---

**The Stack** is a dataset of source code for training code models: 3.1 TB of permissively licensed files in 30 programming languages, collected from repositories on GitHub and released with a near-deduplicated version ([[kocetkov2022stack]], Section 1). A model trained on it is trained on the next-token prediction task over source code, so the dataset fixes the distribution of the inputs and of the target together.

```quote
To stimulate open and responsible research on LLMs for code, we introduce The Stack, a 3.1 TB dataset consisting of permissively licensed source code in 30 programming languages.
```

## Remarks

- The licence filter classifies a repository as permissive when every licence the go-license-detector finds in it is on the source's list, taking GHArchive's licence where the owner set one, and keeps a file if at least one repository that contains it is permissive; the corpus is therefore not a sample of all public code (Section 3.1).
- The source trains 350M-parameter decoder-only transformers on Python subsets of the data; it does not report a model trained on the whole corpus.
- The family properties are left empty because the source states no number of examples or input size in the sense of the catalogue; the size it gives is the size on disk.