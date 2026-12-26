Synthetic deep reverse BJT holdout, preregistered before RUAT runs.
Within declared Is=1e-18 A and Vt=0.026 V, beta alphaF=.99 alphaR=.5.
Base 10 nA injected, 5.7 V collector supply through 100 kΩ.
Independent Ebers-Moll equations Ib=(1/af-1) f +(1/ar-1) r,
Ic=f-r/ar, Ie=r-f/af, f=Is expm1(Vb/Vt), r=Is expm1((Vb-Vc)/Vt).
Solve Ib=1e-8 and Ic=(5.7-Vc)/100000 by mpmath at 90 and 160 digits.
Require reference difference <=1e-70 V/A, Vbe inside envelope and Vbc/Vt
between -200 and -180; full all 4 static time rows, no interpolation.
Compare Vb, Vc <=1e-9 V; collector/base/emitter currents and power
absolute+relative budgets 1e-15 SI+1e-8*|reference|. KCL 1e-12 A,
device dissipation nonnegative; energy ledger source-work balance <=1e-12 J.
Verify sparse actually selected in internal test only; no fallback.
If one backend refuses, retain the refusal and do not redefine success.
