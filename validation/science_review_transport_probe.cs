// C#5 future acceptance probe: compile with the actual desktop client source.
// Receives binary stage packets from check_desktop_science_transport.py only.
// No UI, networking, model execution, or saving. Print digests, not input data.
using System;
using System.Globalization;
using System.IO;
using System.Security.Cryptography;
using System.Text;

internal static class ScienceReviewTransportProbe
{
    static string Digest(byte[] data)
    {
        using (var h=SHA256.Create())
            return BitConverter.ToString(h.ComputeHash(data)).Replace("-","").ToLowerInvariant();
    }

    static int Main(string[] args)
    {
        if(args.Length!=2 || (args[0]!="read" && args[0]!="reject"))return 2;
        ScienceProjectClient.Snapshot s;
        try
        {
            using(var f=File.OpenRead(args[1]))s=ScienceProjectClient.ReadStage(f);
        }
        catch(Exception e)
        {
            if(e is IOException || e is InvalidDataException || e is DecoderFallbackException)
                return args[0]=="reject"?0:1;
            throw;
        }
        if(args[0]=="reject")return 1;
        using(var model=new MemoryStream())
        using(var archive=new MemoryStream())
        {
            if(s.HasEngineering)s.SendModel(model);
            s.SendArchive(archive);
            var sha=Digest(archive.ToArray());
            if(sha!=s.ArchiveDigest || model.Length!=s.EngineeringBytes || archive.Length!=s.ArchiveBytes)return 1;
            Console.WriteLine(String.Format(CultureInfo.InvariantCulture,"{0} {1} {2} {3} {4} {5} {6}",
                s.FormatVersion,s.CoveredRecords,s.SelectedRecords,sha,s.CaptureDigest,
                Digest(model.ToArray()),Digest(new UTF8Encoding(false,true).GetBytes(s.PreviewJson))));
        }
        return 0;
    }
}
