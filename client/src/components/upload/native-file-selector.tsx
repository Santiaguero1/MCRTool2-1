import { useState } from "react";
import { Button } from "@/components/ui/button";
import { FileUp, Folder } from "lucide-react";
import { cn } from "@/lib/utils";
import { useTauriFileOperations, type TauriFileInfo } from "@/hooks/use-tauri";

interface NativeFileSelectorProps {
  onFilesSelected: (files: TauriFileInfo[]) => void;
  className?: string;
  disabled?: boolean;
}

export default function NativeFileSelector({ 
  onFilesSelected, 
  className,
  disabled = false 
}: NativeFileSelectorProps) {
  const [isSelecting, setIsSelecting] = useState(false);
  const { importFiles, isTauri } = useTauriFileOperations();
  
  if (!isTauri) {
    return null; // Don't render in web mode
  }
  
  const handleSelectFiles = async () => {
    try {
      setIsSelecting(true);
      const files = await importFiles();
      
      if (files.length > 0) {
        onFilesSelected(files);
      }
    } catch (error: any) {
      console.error('File selection failed:', error);
      // Handle error appropriately - could show toast notification
    } finally {
      setIsSelecting(false);
    }
  };
  
  return (
    <div
      className={cn(
        "border-2 border-dashed rounded-lg p-8 text-center transition-colors",
        "border-border hover:border-primary/50",
        disabled && "opacity-50 cursor-not-allowed",
        className
      )}
    >
      <Folder className="w-16 h-16 text-muted-foreground mx-auto mb-4" />
      <h4 className="text-lg font-medium text-foreground mb-2">
        Desktop File Import
      </h4>
      <p className="text-muted-foreground mb-4">
        Select MCR files from your local computer
      </p>
      
      <Button
        onClick={handleSelectFiles}
        disabled={disabled || isSelecting}
        className="mb-4"
      >
        <FileUp className="w-4 h-4 mr-2" />
        {isSelecting ? 'Selecting Files...' : 'Browse Files'}
      </Button>
      
      <div className="flex justify-center space-x-4 mb-4">
        <span className="inline-flex items-center px-2 py-1 rounded-full text-xs bg-primary/10 text-primary">
          .mcr
        </span>
        <span className="inline-flex items-center px-2 py-1 rounded-full text-xs bg-primary/10 text-primary">
          .gcode
        </span>
        <span className="inline-flex items-center px-2 py-1 rounded-full text-xs bg-primary/10 text-primary">
          .nc
        </span>
      </div>
      
      <div className="text-sm text-muted-foreground space-y-1">
        <p>Maximum file size: 50MB</p>
        <p>✓ Native file system access</p>
        <p>✓ No upload required</p>
      </div>
    </div>
  );
}