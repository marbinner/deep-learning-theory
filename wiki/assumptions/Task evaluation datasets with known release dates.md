---
type: assumption
summary: The evaluation datasets each carry a known release date, and each model a known training-data collection date, so a dataset can be sorted into one the model's training data could contain and one the paper puts outside.
axis: data
source: "[[li2024task]]"
locator: "Section 3"
review: draft
---

Every evaluation dataset in [[li2024task]]'s tables has a release date, and every model a date at which its training data was collected, so each dataset falls on one side of every model's collection date: before it, where the training data could contain the dataset, or after it, where the paper puts it outside — which its own FOMC caveat says can still be in the training data in effect. The models of [[li2024task]] have collection dates from OpenAI's model documentation and from the papers of the open models (Table 1), and the datasets release dates listed in Table 2.

```quote
We also use the per-LLM division pre-collection and post-collection datasets, which distinguishes datasets that the model was possibly trained on (pre-collection datasets) from the datasets it could not have been trained on (post-collection datasets). Table 1 presents the creation time of the training data for each model. Information about the datasets can be found in the Appendix B, while release dates for each dataset are listed in Table 2.
```

## Remarks

- A dataset on the "could not" side can still be in the training data in effect: the paper names the FOMC dataset, released after the GPT-3 collection dates but tested by its authors with the GPT-3 series, whose content OpenAI may then have used.
