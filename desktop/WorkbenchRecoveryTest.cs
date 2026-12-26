using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using System.Windows.Forms;

internal sealed partial class Workbench
{
    // Hidden synthetic RC tests only: authored revision changes are not review
    // decisions, and the embedded workspace remains locked to the saved source.
    private const string RcOldRow="V5\t1\t5\tV\tdemo\tideal-demo-v1\tideal linear model";
    private const string RcPendingRow="V5\t2\t10\tV\tpending\tsynthetic-recovery-authored-v2\tsynthetic unreviewed 10 V RC recovery";
    private const string RcCollisionRow="V5\t3\t15\tV\tpending\tsynthetic-recovery-authored-v3\tsynthetic unreviewed 15 V RC recovery";
    private const string RcRevisionLock="C23_LOCKED_REVISION V5@1 differs from the original project; use a distinct record revision for new data; source edits do not review records";
    private const string RcWorkspaceLock="C23_LOCKED_WORKSPACE source edit would change embedded variables or history; explicitly repack a separate project";
    private const string RcWorkspaceOriginal="[workspace]\nruat-workspace 1\n"+
        "var\tcapacitances\t1\t2\t1e-6,2e-6\n"+
        "var\tresistances\t1\t3\t500.0,1000.0,2000.0\n"+
        "var\ttau\t3\t2\t0.0005,0.001,0.001,0.002,0.002,0.004\n"+
        "history\t% RC parameter grid, SI units\\nresistances = [500 1000 2000];\\ncapacitances = [1e-6 2e-6];\\ntau = resistances' * capacitances;\n";

    private static string RcTestReplaceOnce(string text,string original,string replacement)
    {
        int at=text.IndexOf(original,StringComparison.Ordinal);
        if(at<0||text.IndexOf(original,at+original.Length,StringComparison.Ordinal)>=0)
            throw new InvalidDataException("Unexpected synthetic RC source shape.");
        return text.Substring(0,at)+replacement+text.Substring(at+original.Length);
    }

    private static void CheckRcTestSource(string text,bool pending)
    {
        string normalized=text.Replace("\r\n","\n");
        string[] lines=normalized.Split('\n');
        int start=normalized.IndexOf("[workspace]\n",StringComparison.Ordinal);
        int end=normalized.IndexOf("[model]\n",StringComparison.Ordinal);
        if(start<0||end<=start||normalized.Substring(start,end-start)!=RcWorkspaceOriginal||
           lines.Count(l=>l.StartsWith("Supply=",StringComparison.Ordinal))!=1||
           !lines.Contains(pending?"Supply=V5@2":"Supply=V5@1")||
           lines.Count(l=>l.StartsWith("V5\t",StringComparison.Ordinal))!=1||
           !lines.Contains(pending?RcPendingRow:RcOldRow)||
           !lines.Contains("Stage=Filter@1")||
           !lines.Contains("Filter\t1\tR=1000:ohm;C=1e-6:F\tdevice\tdemo\tideal-demo-v1\tseries RC, linear")||
           lines.Count(l=>l.StartsWith("check ",StringComparison.Ordinal))!=3||
           !lines.Contains("check I 0 0.005 1e-13")||
           !lines.Contains("check Vc 100 3.1606027941427883 1e-8")||
           !lines.Contains("check Vc 500 4.966310265004573 1e-8"))
            throw new InvalidDataException("Synthetic RC source changed its selected records, locked workspace or authored checks.");
    }

    private static string RcPendingTestDraft(string original)
    {
        CheckRcTestSource(original,false);
        string updated=RcTestReplaceOnce(RcTestReplaceOnce(original,"Supply=V5@1","Supply=V5@2"),RcOldRow,RcPendingRow);
        CheckRcTestSource(updated,true);
        return updated;
    }

    private static string RcCollisionTestDraft(string pending)
    {
        CheckRcTestSource(pending,true);
        return RcTestReplaceOnce(RcTestReplaceOnce(pending,"Supply=V5@2","Supply=V5@3"),RcPendingRow,RcCollisionRow);
    }

    private void CheckRcTestBindings(IDictionary<string,object> result,bool pending)
    {
        var parameters=JsonView.List(JsonView.Map(result["engine"])["parameters"]);
        if(parameters.Count!=3||bindings.Nodes.Count!=3)
            throw new InvalidDataException("RC must retain exactly three parameter bindings.");
        var vin=JsonView.Map(parameters[0]);
        string record=pending?"V5@2":"V5@1",review=pending?"pending":"demo";
        if(!Object.Equals(vin["name"],"Vin")||!Object.Equals(vin["id"],"Supply")||
           Convert.ToDouble(vin["value"],CultureInfo.InvariantCulture)!=(pending?10.0:5.0)||
           !Object.Equals(vin["unit"],"V")||!Object.Equals(vin["record"],record)||
           !Object.Equals(vin["review"],review)||
           !Object.Equals(vin["source"],pending?"synthetic-recovery-authored-v2":"ideal-demo-v1")||
           !Object.Equals(vin["conditions"],pending?"synthetic unreviewed 10 V RC recovery":"ideal linear model")||
           !Object.Equals(vin["review_evidence"],"not_reviewed")||!Object.Equals(vin["identity_verified"],false)||
           !bindings.Nodes[0].Nodes.Cast<TreeNode>().Any(n=>n.Text=="Locked record: "+record)||
           !bindings.Nodes[0].Nodes.Cast<TreeNode>().Any(n=>n.Text=="Declared review: "+review+" (not verified here)"))
            throw new InvalidDataException("RC supply binding or its unverified review state changed.");
        var resistance=JsonView.Map(parameters[1]); var capacitance=JsonView.Map(parameters[2]);
        if(!Object.Equals(resistance["name"],"R")||!Object.Equals(resistance["id"],"Stage.R")||
           Convert.ToDouble(resistance["value"],CultureInfo.InvariantCulture)!=1000.0||
           !Object.Equals(resistance["unit"],"ohm")||
           !Object.Equals(capacitance["name"],"C")||!Object.Equals(capacitance["id"],"Stage.C")||
           Convert.ToDouble(capacitance["value"],CultureInfo.InvariantCulture)!=1e-6||
           !Object.Equals(capacitance["unit"],"F"))
            throw new InvalidDataException("RC original resistance or capacitance changed.");
        foreach(var part in new[]{resistance,capacitance})
            if(!Object.Equals(part["record"],"Filter@1")||!Object.Equals(part["review"],"demo")||
               !Object.Equals(part["source"],"ideal-demo-v1")||!Object.Equals(part["conditions"],"series RC, linear")||
               !Object.Equals(part["review_evidence"],"not_reviewed")||!Object.Equals(part["identity_verified"],false))
                throw new InvalidDataException("RC original Filter provenance changed.");
    }

    private async Task CheckRcTestSaveRefusal(string candidate,string dest,string diagnostic,string originalPath,byte[] originalBytes,bool occupied)
    {
        var doc=Active; string snapshot=doc.Snapshot,path=doc.Path,key=doc.DraftKey;
        var recovered=doc.RecoveredDraft;
        string recoveredText=recovered==null?null:drafts.Read(key,recovered);
        byte[] before=File.Exists(dest)?File.ReadAllBytes(dest):null;
        if((before!=null)!=occupied)throw new InvalidDataException("Unexpected synthetic destination state before refusal.");
        source.Text=candidate;
        if(!dirty||run.Enabled||source.Text!=candidate)
            throw new InvalidDataException("A refused RC edit was not staged as a blocked source draft.");
        string message=null;
        try{await SaveProject(dest,false);}catch(InvalidDataException ex){message=ex.Message;}
        if(message==null||!message.Contains(diagnostic)||(occupied&&message.Contains("C23_"))||
           Active!=doc||doc.Path!=path||doc.Snapshot!=snapshot||!dirty||run.Enabled||source.Text!=candidate||
           !originalBytes.SequenceEqual(File.ReadAllBytes(originalPath))||
           (occupied?(!File.Exists(dest)||!before.SequenceEqual(File.ReadAllBytes(dest))):File.Exists(dest)))
            throw new InvalidDataException("RC save refusal lost its exact guard, draft, original, or destination. Actual: "+message);
        if(recovered!=null&&(doc.RecoveredDraft!=recovered||drafts.Read(key,recovered)!=recoveredText))
            throw new InvalidDataException("A failed RC save consumed or changed the selected recovery copy.");
        Console.WriteLine("PASS strict synthetic RC refusal: "+diagnostic);
    }

    private async Task CheckRcLockedTestRefusals(string original,string dest,string originalPath,byte[] originalBytes)
    {
        CheckRcTestSource(original,false);
        string same=RcTestReplaceOnce(original,"V5\t1\t5\tV","V5\t1\t10\tV");
        string combined=RcTestReplaceOnce(same,"500.0,1000.0,2000.0","550.0,1000.0,2000.0");
        string workspace=RcTestReplaceOnce(original,"500.0,1000.0,2000.0","550.0,1000.0,2000.0");
        // The exact obsolete combined edit and the two independent guards.
        await CheckRcTestSaveRefusal(combined,dest,RcRevisionLock,originalPath,originalBytes,false);
        await CheckRcTestSaveRefusal(same,dest,RcRevisionLock,originalPath,originalBytes,false);
        await CheckRcTestSaveRefusal(workspace,dest,RcWorkspaceLock,originalPath,originalBytes,false);
    }

    internal void SelfTestDraft(string input,string mode,string editedCopy,string results)
    {
        ShowInTaskbar=false;Opacity=0;
        Shown+=async (o,e)=>
        {
            int code=2;
            try
            {
                if(!drafts.Enabled)throw new InvalidOperationException("Set RUAT_DRAFT_DIR to an isolated absolute test directory.");
                byte[] initialFile=File.ReadAllBytes(input);
                await OpenProject(input,null,false);
                var stored=drafts.List(draftKey,draftId);
                if(dirty||source.Text!=initialSource)throw new InvalidDataException("Draft restored without permission.");
                if(mode=="write"||mode=="invalid-write")
                {
                    string latest=mode=="invalid-write"?source.Text+"\nINVALID SOURCE DRAFT\n":
                        isGraph?source.Text.Replace("gain V 3","gain V 4"):
                        RcPendingTestDraft(source.Text);
                    source.Text=latest+"\n# Earlier editor revision\n";
                    if(!dirty||run.Enabled)throw new InvalidDataException("The unvalidated draft was executable.");
                    for(int i=0;i<30&&ownedDraft==null;++i) await Task.Delay(100);
                    if(ownedDraft==null)throw DraftNotPublished("first");
                    if(drafts.Read(draftKey,ownedDraft)!=source.Text)
                        throw new InvalidDataException("First recovery text differs from the editor.");
                    var older=ownedDraft;
                    if(mode=="invalid-write")await CheckLockedRecovery(older,latest);
                    else source.Text=latest;
                    for(int i=0;i<30&&ownedDraft.Revision==older.Revision;++i)await Task.Delay(100);
                    if(ownedDraft.Revision==older.Revision)throw DraftNotPublished("second");
                    if(drafts.Read(draftKey,ownedDraft)!=latest)
                        throw new InvalidDataException("Second recovery text differs from the editor.");
                    bool protectedLatest=false;
                    try{drafts.Remove(draftKey,older);}catch(IOException){protectedLatest=true;}
                    if(!protectedLatest||drafts.Read(draftKey,ownedDraft)!=latest)
                        throw new InvalidDataException("A newer draft revision was discarded using old metadata.");
                    // Close without the normal optional final flush. The next
                    // process can only see the file already written by the timer.
                }
                else if(mode=="none")
                {
                    if(stored.Entries.Count!=0||stored.Unreadable!=0)throw new InvalidDataException("This path should not share a recovery scope.");
                }
                else
                {
                    if(stored.Entries.Count==0)throw new InvalidDataException("No stored recovery copy found.");
                    if(mode=="discard")
                    {
                        drafts.Remove(draftKey,stored.Entries[0]);
                        if(drafts.List(draftKey,draftId).Entries.Count!=stored.Entries.Count-1)
                            throw new InvalidDataException("Discard removed an unrelated draft.");
                    }
                    else
                    {
                        var baseline=await RunProject(!isGraph&&results!=null?results+"-before":null);
                        if(isGraph&&GraphValue(baseline)!=6.0)throw new InvalidDataException("Unrestored graph did not retain 6 V.");
                        if(!isGraph)
                        {
                            if((string)baseline["point_checks"]!="pass"||(string)JsonView.Map(baseline["reference"])["status"]!="unchecked")
                                throw new InvalidDataException("Original RC checks changed.");
                            CheckRcTestSource(initialSource,false);
                            CheckRcTestBindings(baseline,false);
                            if(results!=null)CheckRcCsv(results+"-before",5.0);
                        }
                        bool allowed=mode!="stale",checkedButton=false;
                        using(var dlg=new RecoveryDialog(drafts,draftKey,baseDigest,draftId,true))
                        {
                            dlg.Opacity=0;
                            dlg.Shown+=(sender,args)=>dlg.SmokeSelect(allowed,ref checkedButton);
                            var response=dlg.ShowDialog(this);
                            if(!checkedButton || (response==DialogResult.OK)!=allowed)
                                throw new InvalidDataException("Recovery button state failed.");
                            if(allowed)ApplyDraft(dlg.SelectedDraft,dlg.SelectedSource);
                        }
                        if(allowed)
                        {
                            if(!dirty||run.Enabled)throw new InvalidDataException("Restored text lost the draft boundary.");
                            if(mode=="invalid-recover")
                            {
                                bool rejected=false;
                                try{await SaveProject(editedCopy,false);}catch(InvalidDataException){rejected=true;}
                                if(!rejected||File.Exists(editedCopy)||!source.Text.Contains("INVALID SOURCE DRAFT"))
                                    throw new InvalidDataException("Invalid draft was not safely preserved.");
                            }
                            else
                            {
                                string expectedRc=null;
                                if(!isGraph)
                                {
                                    expectedRc=RcPendingTestDraft(initialSource);
                                    var selected=Active.RecoveredDraft;
                                    if(source.Text!=expectedRc||selected==null||drafts.Read(draftKey,selected)!=expectedRc)
                                        throw new InvalidDataException("Explicit RC recovery did not restore the exact pending revision.");
                                    await CheckRcLockedTestRefusals(initialSource,editedCopy,input,initialFile);
                                    // Restore the exact selected legal draft after proving the obsolete edits refuse.
                                    source.Text=expectedRc;
                                    if(source.Text!=expectedRc||Active.RecoveredDraft!=selected||drafts.Read(draftKey,selected)!=expectedRc||
                                       !dirty||run.Enabled)
                                        throw new InvalidDataException("RC negative checks changed the selected legal draft.");
                                }
                                if(hasReference)
                                {
                                    bool refused=false;
                                    try{await SaveProject(editedCopy,false);}catch(InvalidDataException){refused=true;}
                                    if(!refused||File.Exists(editedCopy))
                                        throw new InvalidDataException("Restoration detached the reference without permission.");
                                }
                                string old=draftKey;
                                await SaveProject(editedCopy,hasReference);
                                if(drafts.List(old,Guid.Empty).Entries.Count!=stored.Entries.Count-1)
                                    throw new InvalidDataException("Saving a restored copy left extra recovery entries.");
                                var updated=await RunProject(results);
                                if(isGraph)
                                {
                                    if(GraphValue(updated)!=8.0 || (string)updated["point_checks"]!="unchecked")
                                        throw new InvalidDataException("Restored graph did not yield unchecked 8 V.");
                                }
                                else
                                {
                                    CheckRcCsv(results,10.0);
                                    CheckRcTestSource(source.Text,true);
                                    CheckRcTestBindings(updated,true);
                                    if(source.Text!=expectedRc||dirty||(string)updated["point_checks"]!="fail"||
                                       (string)JsonView.Map(updated["reference"])["status"]!="unchecked")
                                        throw new InvalidDataException("RC recovery changed the exact pending source, workspace or authored checks.");
                                }
                            }
                        }
                        else if(dirty||source.Text!=initialSource)
                            throw new InvalidDataException("A stale draft changed the editor.");
                    }
                }
                if(!initialFile.SequenceEqual(File.ReadAllBytes(input)))
                    throw new InvalidDataException("Recovery changed the original source.");
                code=0;
            }
            catch(Exception ex){Console.Error.WriteLine(ex);}
            finally{dirty=false;Program.ExitCode=code;Close();}
        };
    }

    private InvalidDataException DraftNotPublished(string which)
    {
        return new InvalidDataException("No "+which+" recovery revision within deadline; timer="+
            draftTimer.Enabled+", pending="+Active.DraftDue.HasValue+". "+Active.RecoveryMessage);
    }

    // Only the test-created copy in this isolated recovery scope is locked.
    // Allow reading but not replacing it until one real timer attempt fails.
    private async Task CheckLockedRecovery(DraftEntry older,string latest)
    {
        var doc=Active;
        string original=source.Text;
        string path=Path.Combine(Environment.GetEnvironmentVariable("RUAT_DRAFT_DIR"),"v1",
            doc.DraftKey,older.Id.ToString("N")+".draft");
        using(var held=new FileStream(path,FileMode.Open,FileAccess.Read,FileShare.Read))
        {
            source.Text=latest;
            var due=doc.DraftDue;
            for(int i=0;i<30&&doc.DraftDue==due;++i)await Task.Delay(100);
            if(!due.HasValue||!doc.DraftDue.HasValue||doc.DraftDue==due||!draftTimer.Enabled)
                throw new InvalidDataException("No retry queued for a locked recovery copy. "+doc.RecoveryMessage);
            if(doc.OwnedDraft!=older||doc.LastPersisted!=original||drafts.Read(doc.DraftKey,older)!=original)
                throw new InvalidDataException("A failed recovery write advanced the saved revision.");
        }
        // No new edit: the normal second-revision checks require a real retry.
    }

    private static double GraphValue(IDictionary<string,object> r)
    {
        var report=JsonView.Map(r["engine"]);
        var final=JsonView.Map(JsonView.List(report["final"])[0]);
        return Convert.ToDouble(final["value"],CultureInfo.InvariantCulture);
    }
}
