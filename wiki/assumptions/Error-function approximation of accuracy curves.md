---
type: assumption
summary: Training accuracy and validation accuracy are both well approximated by error functions with their own amplitude, width and jump time.
axis: trajectory
source: "[[miller2024sharpness]]"
locator: "Section 2, Assumption 2"
review: draft
---

The source assumes that both accuracy curves are well approximated by an error function, with the vertical range fixed by the baseline and final accuracy. It fits the amplitude and offset to the observed accuracy range and reads the width parameters and jump times from the fits.

```quote
We assume that both $\mathcal{A}_{\mathrm{tr}}$ and $\mathcal{A}_{\mathrm{gen}}$ are well approximated by the functional form

$$\mathcal{A}_{\mathrm{tr/gen}}(t)=a\mathrm{Erf}\left(s_{\mathrm{tr/gen}}(t-t^{*}_{\mathrm{tr/gen}})\right)+b,$$

(4)
```

## Remarks

- The source checks the fit quality in its two settings and notes that the fit is best in the linear region of the jump; it also observes that for typical S-shaped curves the parameters of the shared form are determined by the accuracy jump and baseline.
