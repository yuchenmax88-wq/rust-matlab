# Existing session scope precedent

The exact N7e1 root frozen contract SHA5380fa01434b9b38720d3142b34bf4909515079afc97e3f7079794c034ed04a1 specifies no C64 persistent session input. Both native session startup and :load of a valid NVCOMPL1 header explicitly reject R_NATIVE_COMPLEX_SCOPE at compile stage, kernels_started=0, before input payload, following existing CSC precedent in native_calc/session.rs. A failed :load retains previous session values and budget. No session behavior expansion. All other N7e1 semantics unchanged.
