---
type: assumption
summary: Each feature is absent with a fixed probability, and when present contributes an unmasked feature value drawn uniformly from a fixed interval; the inputs are sparse sums of these features.
axis: data
source: "[[braun2025apd]]"
locator: "Appendix D"
review: draft
---

Each of the $N$ features of an input is either absent, contributing nothing, or present, contributing a feature value drawn uniformly from a fixed interval; a datapoint activates only some of the features, and the rest contribute nothing. The interval and whether a present feature is one-hot are fixed by the source of each model.

```quote
The datasets consist of samples with each of the $100$ input features taking values in the range $[-1,1]$ (uniformly) with probability $0.01$ and $0$ otherwise.
```

> [!notation]
> - $N$ — the number of input features.

## Remarks

- The source states this condition for the compressed-computation models in its appendix; its toy model of superposition instead takes the present features to be one-hot and scaled uniformly on $[0,1]$, which [[Sparse one-hot feature inputs]] records.
- This is weaker than [[Sparse one-hot feature inputs]] on the same part of the setup: a present feature may here be any value in the interval, not a one-hot vector scaled to it.
