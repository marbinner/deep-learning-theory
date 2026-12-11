---
type: assumption
summary: The sparse autoencoders and transcoders are trained on 60 million tokens of OpenWebText and evaluated on 3.2 million tokens of the same corpus.
axis: data
source: "[[dunefsky2024transcoders]]"
locator: "Section 4.2.2 and Appendix E"
review: draft
---

The sparse autoencoders and [[Transcoder|transcoders]] are trained on 60 million tokens of OpenWebText, in batches of 4096 sequences of 128 tokens, and evaluated on 3.2 million tokens of the same corpus. All the dictionaries receive the training data in the same order, from the same random seed.

```quote
The SAEs and transcoders were trained on 60 million tokens of the OpenWebText dataset.
```

## Remarks

- The evaluation is stated in Section 4.2.2: "We evaluated each SAE and transcoder on the same 3.2M tokens of OpenWebText data". The batch size and the context length are from Appendix E.
- The corpus is OpenWebText, which the wiki plans as a page and has not written, so the note names the corpus rather than linking to it.
