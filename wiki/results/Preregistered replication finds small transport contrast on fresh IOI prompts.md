---
type: result
summary: "A preregistered replication on 24 fresh IOI prompts in GPT-2 small met both smallness criteria in all 8 templates: median RMS below 0.10 logits and below 1% of the B-arm swing."
rigor: empirical
provenance: published
source: "[[kadu2026what]]"
locator: "Section 5, 'A preregistered replication agrees on size'; Appendix O"
assumes: ["[[Indirect object identification task]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, algorithm]
about: ["[[Activation patching]]"]
architectures: ["[[Transformers]]"]
review: draft
---

Before collecting new data, the authors registered a replication of the transport contrast on 24 fresh prompts, three from each of 8 IOI templates of [[wang2023interpretability]] not used in the exploratory run, with the same heads, controls, design and analysis. For each prompt they take the median root-mean-square transport contrast over its screened published captures, and each template is summarised by the median over its three prompts. The absolute root mean square was below 0.10 logits in 8 of 8 templates. The root mean square relative to the B-arm swing was below 1% in 8 of 8 templates, with template medians from 0.519% to 0.882%. Both registered smallness criteria passed; the margins were set after the exploratory analysis, and the paper says the relative margin is the more informative one.

```quote
Before collecting new data, we registered a replication (Appendix O). It used $24$ fresh prompts, three from each of $8$ IOI templates of Wang et al. (2023) that we had not used, with the same heads, controls, design and analysis. For each prompt we take the median RMS over its screened published captures. Each template is then summarised by the median over its three prompts. The absolute RMS was below $0.10$ logits in $8/8$ templates. The RMS relative to the B-arm swing was below $1\%$ in $8/8$, with template medians from $0.519\%$ to $0.882\%$. Both registered smallness criteria passed.
```

## Method

The replication was preregistered before new data were collected (Appendix O). It used 24 fresh prompts, three from each of 8 IOI templates of [[wang2023interpretability]] that were not used in the exploratory run, with the same four S-Inhibition heads, three Name Movers, early-head controls, design and analysis as the exploratory study in GPT-2 small (Section 5). For each prompt the median root mean square over its screened published captures is taken, and each template is summarised by the median over its three prompts. The two registered criteria are that the absolute root mean square be below 0.10 logits in at least 7 of 8 templates and the relative root mean square, divided by the B-arm swing, be below 1% in at least 7 of 8 templates; the source notes that it also measured the float32 numerical floor by re-executing rows in reverse order with a different batch size.

## Remarks

The source reports that the comparison with control heads remained unresolved because most control contrasts did not clear ten times the float32 floor, and it therefore says the preregistered rule requiring every criterion to pass leaves the transport result exploratory as a whole (Section 5). Individual screened captures can be larger than the template medians: over screened published captures the 90th percentile of the relative root mean square was 1.85% and the maximum 6.86% (Section 5).
