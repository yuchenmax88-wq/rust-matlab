// Independent integer group admission references; canonical LF.
const CASES:&[AdmissionCase]=&[
AdmissionCase{lengths:GroupLengthsV1{scratch_u32:5,final_u64:3,final_f64:2},ctx:100,job:100,work_ctx:100,work_job:100,slots:(2,1,1),code:Code::MetadataLimit,dim:Dim::ReservationSlots,layer:Layer::Metadata,need:3,cap:2},
AdmissionCase{lengths:GroupLengthsV1{scratch_u32:5,final_u64:3,final_f64:2},ctx:100,job:100,work_ctx:100,work_job:100,slots:(3,1,1),code:Code::MetadataLimit,dim:Dim::OwnerSlots,layer:Layer::Metadata,need:2,cap:1},
AdmissionCase{lengths:GroupLengthsV1{scratch_u32:5,final_u64:3,final_f64:2},ctx:100,job:100,work_ctx:100,work_job:100,slots:(3,2,1),code:Code::MetadataLimit,dim:Dim::PinSlots,layer:Layer::Metadata,need:2,cap:1},
AdmissionCase{lengths:GroupLengthsV1{scratch_u32:5,final_u64:3,final_f64:2},ctx:100,job:100,work_ctx:100,work_job:100,slots:(0,0,0),code:Code::MetadataLimit,dim:Dim::ReservationSlots,layer:Layer::Metadata,need:3,cap:0},
AdmissionCase{lengths:GroupLengthsV1{scratch_u32:5,final_u64:3,final_f64:2},ctx:59,job:59,work_ctx:100,work_job:100,slots:(3,2,2),code:Code::ResidentLimit,dim:Dim::ResidentBytes,layer:Layer::Context,need:60,cap:59},
AdmissionCase{lengths:GroupLengthsV1{scratch_u32:5,final_u64:3,final_f64:2},ctx:100,job:59,work_ctx:100,work_job:100,slots:(3,2,2),code:Code::ResidentLimit,dim:Dim::ResidentBytes,layer:Layer::Job,need:60,cap:59},
AdmissionCase{lengths:GroupLengthsV1{scratch_u32:5,final_u64:3,final_f64:2},ctx:100,job:100,work_ctx:9,work_job:9,slots:(3,2,2),code:Code::WorkLimit,dim:Dim::WorkCredits,layer:Layer::Context,need:10,cap:9},
AdmissionCase{lengths:GroupLengthsV1{scratch_u32:5,final_u64:3,final_f64:2},ctx:100,job:100,work_ctx:100,work_job:9,slots:(3,2,2),code:Code::WorkLimit,dim:Dim::WorkCredits,layer:Layer::Job,need:10,cap:9},
AdmissionCase{lengths:GroupLengthsV1{scratch_u32:0,final_u64:0,final_f64:0},ctx:0,job:0,work_ctx:0,work_job:0,slots:(2,2,2),code:Code::MetadataLimit,dim:Dim::ReservationSlots,layer:Layer::Metadata,need:3,cap:2},
AdmissionCase{lengths:GroupLengthsV1{scratch_u32:0,final_u64:0,final_f64:0},ctx:0,job:0,work_ctx:0,work_job:0,slots:(3,1,2),code:Code::MetadataLimit,dim:Dim::OwnerSlots,layer:Layer::Metadata,need:2,cap:1},
];
