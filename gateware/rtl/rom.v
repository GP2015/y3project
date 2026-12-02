`define FIRMWARE_FILE "../../build/seven_seg.hex"

module rom (
    input wire enable,
    input wire [14:0] addr,
    output wire [31:0] rdata
);
    reg [31:0] mem[32768];

    initial begin
        $readmemh(`FIRMWARE_FILE, mem);
    end

    assign rdata = enable ? mem[addr] : 32'b0;
endmodule
