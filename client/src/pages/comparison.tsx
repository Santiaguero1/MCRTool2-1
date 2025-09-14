import { useState } from "react";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { useQuery, useMutation, useQueryClient } from "@tanstack/react-query";
import { useMcrFiles } from "@/hooks/use-mcr-files";
import { useToast } from "@/hooks/use-toast";
import { useTauriFileOperations } from "@/hooks/use-tauri";
import { UnifiedAPI } from "@/lib/api";
import DiffViewer from "@/components/comparison/diff-viewer";
import { GitCompare, Plus, Minus, Edit, Percent, FileText, HardDrive } from "lucide-react";
import type { McrFile, Comparison } from "@shared/schema";

interface ComparisonResult {
  comparison: Comparison;
  details: {
    addedLines: number;
    removedLines: number;
    modifiedLines: number;
    similarity: number;
    differences: any[];
    summary: string;
  };
}

export default function ComparisonPage() {
  const { toast } = useToast();
  const queryClient = useQueryClient();
  const { data: files = [] } = useMcrFiles();
  const { isTauri, exportReport } = useTauriFileOperations();
  
  const [originalFileId, setOriginalFileId] = useState<string>("");
  const [modifiedFileId, setModifiedFileId] = useState<string>("");
  const [comparisonResult, setComparisonResult] = useState<ComparisonResult | null>(null);

  const { data: originalFile } = useQuery<McrFile>({
    queryKey: ["mcr-files", originalFileId],
    queryFn: () => UnifiedAPI.getMcrFile(originalFileId),
    enabled: !!originalFileId,
  });

  const { data: modifiedFile } = useQuery<McrFile>({
    queryKey: ["mcr-files", modifiedFileId],
    queryFn: () => UnifiedAPI.getMcrFile(modifiedFileId),
    enabled: !!modifiedFileId,
  });

  const { data: comparisons = [] } = useQuery<Comparison[]>({
    queryKey: ["comparisons"],
    queryFn: () => UnifiedAPI.getComparisons(),
  });

  const compareMutation = useMutation({
    mutationFn: async (data: { originalFileId: string; modifiedFileId: string }) => {
      return await UnifiedAPI.createComparison(data.originalFileId, data.modifiedFileId);
    },
    onSuccess: (data: ComparisonResult) => {
      setComparisonResult(data);
      queryClient.invalidateQueries({ queryKey: ["comparisons"] });
      toast({
        title: "Comparison completed",
        description: "Files have been compared successfully.",
      });
    },
    onError: (error: Error) => {
      toast({
        title: "Comparison failed",
        description: error.message,
        variant: "destructive",
      });
    },
  });

  const handleStartComparison = () => {
    if (!originalFileId || !modifiedFileId) {
      toast({
        title: "Selection required",
        description: "Please select both files to compare.",
        variant: "destructive",
      });
      return;
    }

    if (originalFileId === modifiedFileId) {
      toast({
        title: "Invalid selection",
        description: "Please select different files to compare.",
        variant: "destructive",
      });
      return;
    }

    compareMutation.mutate({ originalFileId, modifiedFileId });
  };

  return (
    <div className="space-y-6" data-testid="comparison-page">
      <Card data-testid="comparison-setup-card">
        <CardHeader>
          <div className="flex items-center justify-between">
            <CardTitle>MCR File Comparison</CardTitle>
            <Button 
              onClick={handleStartComparison}
              disabled={!originalFileId || !modifiedFileId || compareMutation.isPending}
              data-testid="button-new-comparison"
            >
              <GitCompare className="w-4 h-4 mr-2" />
              {compareMutation.isPending ? "Comparing..." : "Compare Files"}
            </Button>
          </div>
        </CardHeader>
        <CardContent>
          {/* File Selection */}
          <div className="grid grid-cols-1 md:grid-cols-2 gap-6 mb-6">
            <div>
              <Label className="text-sm font-medium mb-2">Original File</Label>
              <Select value={originalFileId} onValueChange={setOriginalFileId}>
                <SelectTrigger data-testid="select-original-file">
                  <SelectValue placeholder="Select file..." />
                </SelectTrigger>
                <SelectContent>
                  {files.map((file) => (
                    <SelectItem key={file.id} value={file.id}>
                      {file.filename}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
            <div>
              <Label className="text-sm font-medium mb-2">Modified File</Label>
              <Select value={modifiedFileId} onValueChange={setModifiedFileId}>
                <SelectTrigger data-testid="select-modified-file">
                  <SelectValue placeholder="Select file..." />
                </SelectTrigger>
                <SelectContent>
                  {files.map((file) => (
                    <SelectItem key={file.id} value={file.id}>
                      {file.filename}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
          </div>

          {/* Comparison Results */}
          {comparisonResult && (
            <>
              <div className="grid grid-cols-1 lg:grid-cols-4 gap-6 mb-6">
                <Card className="p-4" data-testid="stat-added-lines">
                  <div className="flex items-center space-x-2 mb-2">
                    <Plus className="w-4 h-4 text-emerald-500" />
                    <span className="text-sm font-medium">Added Lines</span>
                  </div>
                  <p className="text-2xl font-bold text-emerald-500">
                    {comparisonResult.details.addedLines}
                  </p>
                </Card>
                <Card className="p-4" data-testid="stat-removed-lines">
                  <div className="flex items-center space-x-2 mb-2">
                    <Minus className="w-4 h-4 text-red-500" />
                    <span className="text-sm font-medium">Removed Lines</span>
                  </div>
                  <p className="text-2xl font-bold text-red-500">
                    {comparisonResult.details.removedLines}
                  </p>
                </Card>
                <Card className="p-4" data-testid="stat-modified-lines">
                  <div className="flex items-center space-x-2 mb-2">
                    <Edit className="w-4 h-4 text-amber-500" />
                    <span className="text-sm font-medium">Modified Lines</span>
                  </div>
                  <p className="text-2xl font-bold text-amber-500">
                    {comparisonResult.details.modifiedLines}
                  </p>
                </Card>
                <Card className="p-4" data-testid="stat-similarity">
                  <div className="flex items-center space-x-2 mb-2">
                    <Percent className="w-4 h-4 text-blue-500" />
                    <span className="text-sm font-medium">Similarity</span>
                  </div>
                  <p className="text-2xl font-bold text-blue-500">
                    {comparisonResult.details.similarity.toFixed(1)}%
                  </p>
                </Card>
              </div>

              {/* Side-by-side Comparison */}
              {originalFile && modifiedFile && (
                <DiffViewer
                  originalContent={originalFile.content}
                  modifiedContent={modifiedFile.content}
                  originalFilename={originalFile.filename}
                  modifiedFilename={modifiedFile.filename}
                  differences={comparisonResult.details.differences}
                />
              )}

              {/* Comparison Summary */}
              <Card className="mt-6" data-testid="comparison-summary">
                <CardHeader>
                  <div className="flex items-center justify-between">
                    <CardTitle className="text-sm font-medium">Key Differences Summary</CardTitle>
                    {isTauri && (
                      <Button
                        size="sm"
                        variant="outline"
                        onClick={async () => {
                          try {
                            const reportContent = `# MCR File Comparison Report\n\n## Files Compared\n- Original: ${originalFile?.filename}\n- Modified: ${modifiedFile?.filename}\n\n## Statistics\n- Added Lines: ${comparisonResult.details.addedLines}\n- Removed Lines: ${comparisonResult.details.removedLines}\n- Modified Lines: ${comparisonResult.details.modifiedLines}\n- Similarity: ${comparisonResult.details.similarity.toFixed(1)}%\n\n## Summary\n${comparisonResult.details.summary}\n\n## Generated on: ${new Date().toLocaleString()}`;
                            const filename = `comparison_${originalFile?.filename || 'file1'}_vs_${modifiedFile?.filename || 'file2'}_${new Date().toISOString().split('T')[0]}.md`;
                            const savedPath = await exportReport(filename, reportContent);
                            toast({
                              title: "Export successful",
                              description: `Comparison report saved to ${savedPath}`,
                            });
                          } catch (error: any) {
                            toast({
                              title: "Export failed",
                              description: error.message,
                              variant: "destructive",
                            });
                          }
                        }}
                      >
                        <HardDrive className="w-4 h-4 mr-2" />
                        Export Report
                      </Button>
                    )}
                  </div>
                </CardHeader>
                <CardContent>
                  <p className="text-sm text-muted-foreground">
                    {comparisonResult.details.summary}
                  </p>
                </CardContent>
              </Card>
            </>
          )}
        </CardContent>
      </Card>

      {/* Recent Comparisons */}
      {comparisons.length > 0 && (
        <Card data-testid="recent-comparisons-card">
          <CardHeader>
            <CardTitle>Recent Comparisons</CardTitle>
          </CardHeader>
          <CardContent>
            <div className="space-y-3">
              {comparisons.slice(0, 5).map((comparison) => (
                <div 
                  key={comparison.id} 
                  className="flex items-center justify-between p-3 bg-background rounded-lg border border-border"
                  data-testid={`comparison-${comparison.id}`}
                >
                  <div>
                    <p className="text-sm font-medium">
                      Comparison #{comparison.id.slice(-8)}
                    </p>
                    <p className="text-xs text-muted-foreground">
                      {new Date(comparison.createdAt).toLocaleDateString()} • 
                      {Number(comparison.similarity).toFixed(1)}% similarity
                    </p>
                  </div>
                  <Button variant="ghost" size="sm" data-testid={`view-comparison-${comparison.id}`}>
                    View
                  </Button>
                </div>
              ))}
            </div>
          </CardContent>
        </Card>
      )}
    </div>
  );
}
